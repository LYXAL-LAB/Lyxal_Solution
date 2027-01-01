// SPDX-License-Identifier: AGPL-3.0-only
//
// Écrit pour Lyxal d'après la RFC 6350 et la RFC 2426. Équivalences d'Apple et de Microsoft
// (`X-ABDATE`, `X-ABShowAs`, `X-ANNIVERSARY`, `X-APPLE-OMIT-YEAR`…) comparées à sabre/vobject et à
// Evolution, sans copie : voir SOURCES.md.

//! Conversion d'une carte vers la 3.0 ou la 4.0, pour un appareil qui ne lit pas l'autre.
//!
//! Une propriété sans équivalent est recopiée telle quelle, jamais abandonnée. Le texte rendu
//! n'est jamais rangé : le texte reçu reste la référence.

use super::{
    date::{basic_offset, extended_offset, PartialDate},
    media,
    model::{Entry, Vcard, VcardVersion},
    names::{Dialect, Property, ValueType},
    parse::{caret, parse_vcards},
    value::{is_uri, Value},
    write::{binary_params, declared_type, value_param},
};
use crate::text::{escape_text, push_line, Caret, ContentLine, Head, Newline, Param};
use crate::{DavFormatError, Limits};
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
};

/// Année donnée par Apple à une date qui n'en a pas.
const OMITTED_YEAR: i16 = 1604;
const OMIT_YEAR: &str = "X-APPLE-OMIT-YEAR";
pub(crate) const ANNIVERSARY_LABEL: &str = "_$!<Anniversary>!$_";

/// Relations qu'un libellé d'Apple et un `TYPE` de `RELATED` nomment tous deux.
const RELATIONS: [(&str, &str); 4] = [
    ("spouse", "_$!<Spouse>!$_"),
    ("child", "_$!<Child>!$_"),
    ("parent", "_$!<Parent>!$_"),
    ("friend", "_$!<Friend>!$_"),
];

impl Vcard {
    /// Carte dans cette version. Une carte déjà dans la version demandée est rendue à l'octet
    /// près ; sinon le texte est converti, en `CRLF` et lignes repliées à 75 octets. `FN`, et `N`
    /// en 3.0, sont ajoutés s'ils manquent et que la carte a de quoi les remplir.
    pub fn render(&self, version: VcardVersion) -> Cow<'_, str> {
        if self.version() == Some(version) {
            return Cow::Borrowed(self.source.as_str());
        }
        Cow::Owned(Converter::new(self, version).run(version))
    }

    /// Carte 4.0 au même contenu, même si celle-ci l'est déjà : toute valeur y tient sur une ligne
    /// logique, ce qu'une édition demande.
    pub(crate) fn rewritten(&self) -> String {
        Converter::new(self, VcardVersion::V4).run(VcardVersion::V4)
    }

    /// Vue 4.0 de la carte, ligne à ligne : rien n'est ajouté.
    pub(crate) fn upgrade(&self) -> Result<Upgraded, DavFormatError> {
        let first = self.upgrade_once()?;
        let is_control = |c: char| c.is_ascii_control() && !matches!(c, '\t' | '\r' | '\n');
        if !self.source.as_str().contains(is_control) {
            return Ok(first);
        }
        // La conversion retire les caractères de contrôle : une ligne qu'ils rendaient illisible
        // peut avoir pris un sens.
        let second = first.card.upgrade_once()?;
        let origin = |place: usize| first.origins.get(place).copied().flatten();
        let origins = second.origins.iter();
        let origins = origins.map(|place| place.and_then(origin)).collect();
        let mut absorbed = first.absorbed.clone();
        for (place, owner) in second.absorbed.iter().enumerate() {
            let owner = owner.and_then(origin);
            let place = origin(place).and_then(|place| absorbed.get_mut(place));
            if let (Some(place), Some(owner)) = (place, owner) {
                *place = Some(owner);
            }
        }
        Ok(Upgraded {
            card: second.card,
            origins,
            absorbed,
        })
    }

    fn upgrade_once(&self) -> Result<Upgraded, DavFormatError> {
        let converter = Converter::new(self, VcardVersion::V4);
        let anniversary = converter.anniversary();
        let mut text = String::with_capacity(self.source.as_str().len() + 64);
        push(&mut text, fixed("BEGIN", "VCARD"), Dialect::V4);
        push(&mut text, fixed("VERSION", "4.0"), Dialect::V4);
        let mut absorbed = vec![None; self.entries.len()];
        // Place de la propriété d'origine de chaque ligne, après `BEGIN` et `VERSION`.
        let mut lines = Vec::with_capacity(self.entries.len());
        for (index, entry) in self.entries.iter().enumerate() {
            if entry.name == Property::Version {
                continue;
            }
            if let Some(draft) = converter.upgraded(index, entry, anniversary.as_ref()) {
                push(&mut text, draft, Dialect::V4);
                lines.push(index);
            } else if let Some(absorbed) = absorbed.get_mut(index) {
                *absorbed = converter.absorber(index, entry, anniversary.as_ref());
            }
        }
        push(&mut text, fixed("END", "VCARD"), Dialect::V4);
        let mut cards = parse_vcards(text.as_bytes(), &converted_limits())?.value;
        let mut card = cards.pop().ok_or(DavFormatError::NotVcard)?;
        // Un fichier que la conversion vient de rendre lisible : son type est dans `data:`.
        for entry in &mut card.entries {
            if matches!(entry.value, Value::Binary(_)) {
                take_media_types(&entry.name, &mut entry.params);
            }
        }
        let origins = card.entries.iter().map(|entry| {
            let line = usize::try_from(entry.line()?.0).ok()?;
            lines.get(line.checked_sub(2)?).copied()
        });
        let origins = origins.collect();
        Ok(Upgraded {
            card,
            origins,
            absorbed,
        })
    }
}

/// Carte vue en 4.0.
pub(crate) struct Upgraded {
    pub card: Vcard,
    /// Pour chaque propriété de `card`, sa place dans la carte d'origine.
    pub origins: Vec<Option<usize>>,
    /// Pour chaque propriété d'origine passée dans une autre, la place de celle-ci.
    pub absorbed: Vec<Option<usize>>,
}

/// Une ligne convertie peut être plus longue que celle dont elle vient ; sa carte est déjà bornée.
fn converted_limits() -> Limits {
    let limits = Limits::default();
    Limits {
        max_input_bytes: 8 * limits.max_input_bytes,
        max_line_bytes: 8 * limits.max_line_bytes,
        max_text_line_bytes: 8 * limits.max_line_bytes,
        max_lines: 2 * limits.max_lines,
        max_params_per_entry: 2 * limits.max_params_per_entry,
        max_total_values: 4 * limits.max_total_values,
        ..limits
    }
}

/// Ce que des lignes neuves doivent savoir de la carte 3.0 qui les reçoit.
pub(crate) struct Surroundings<'c> {
    /// Groupes déjà pris, en minuscules.
    pub groups: &'c HashSet<String>,
    /// La carte a déjà un anniversaire : la 3.0 n'a qu'une place pour ses formes d'Apple.
    pub anniversary: bool,
}

/// Lignes 3.0 de chacune de ces propriétés 4.0. Refusées si la 3.0 ne sait pas les porter.
pub(crate) fn downgrade(
    entries: &[Entry],
    surroundings: &Surroundings,
) -> Result<Vec<Vec<ContentLine>>, DavFormatError> {
    let mut text = String::from("BEGIN:VCARD\r\nVERSION:4.0\r\n");
    for entry in entries {
        push_line(
            &mut text,
            &entry.to_line(VcardVersion::V4)?,
            &converted_limits(),
        )?;
    }
    text.push_str("END:VCARD\r\n");
    let mut cards = parse_vcards(text.as_bytes(), &converted_limits())?.value;
    let card = cards.pop().ok_or(DavFormatError::NotVcard)?;
    let mut converter = Converter::new(&card, VcardVersion::V3);
    for group in surroundings.groups {
        converter.groups.entry(group.clone()).or_default();
    }
    converter.has_anniversary = surroundings.anniversary;
    if card.entries.len() != entries.len() + 1 {
        return Err(DavFormatError::Unwritable);
    }
    let mut all = Vec::with_capacity(entries.len());
    for (index, entry) in card.entries.iter().enumerate().skip(1) {
        let mut lines = Vec::with_capacity(1);
        for mut draft in converter.downgraded(index, entry) {
            // Un `tel:` abrégé ne se relirait pas à l'identique.
            if let (Property::Tel, Value::Uri(uri)) = (&entry.name, &entry.value) {
                draft.value.clone_from(uri);
                draft.params.retain(|param| !param.is("VALUE"));
                draft.params.push(value_param(ValueType::Uri));
            }
            let line =
                ContentLine::compose(&draft.name, &draft.params, &draft.value, caret(Dialect::V3))?;
            lines.push(match &draft.group {
                Some(group) => line.in_group(group)?,
                None => line,
            });
        }
        all.push(lines);
    }
    Ok(all)
}

/// Ligne à écrire : valeur déjà codée.
struct Draft {
    group: Option<String>,
    name: String,
    params: Vec<Param>,
    value: String,
}

struct Converter<'c> {
    card: &'c Vcard,
    to: Dialect,
    /// Places des propriétés de chaque groupe, dont le nom est en minuscules.
    groups: HashMap<String, Vec<usize>>,
    next_group: usize,
    /// Un anniversaire existe hors de cette carte.
    has_anniversary: bool,
}

fn groups(entries: &[Entry]) -> HashMap<String, Vec<usize>> {
    let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
    for (place, entry) in entries.iter().enumerate() {
        if let Some(group) = &entry.group {
            groups
                .entry(group.to_ascii_lowercase())
                .or_default()
                .push(place);
        }
    }
    groups
}

impl<'c> Converter<'c> {
    fn new(card: &'c Vcard, version: VcardVersion) -> Self {
        Self {
            card,
            to: version.dialect(),
            groups: groups(&card.entries),
            next_group: 1,
            has_anniversary: false,
        }
    }

    fn run(mut self, version: VcardVersion) -> String {
        let card = self.card;
        let mut out = String::with_capacity(card.source.as_str().len() + 64);
        push(&mut out, fixed("BEGIN", "VCARD"), self.to);
        push(&mut out, fixed("VERSION", version.as_str()), self.to);
        let missing = |name| card.entry(&name).is_none();
        let display_name = card.display_name();
        if missing(Property::Fn) && !display_name.is_empty() {
            push(&mut out, fixed("FN", &escaped(&display_name)), self.to);
        }
        if self.to == Dialect::V3 && missing(Property::N) {
            push(&mut out, fixed("N", ";;;;"), self.to);
        }
        let anniversary = (self.to == Dialect::V4)
            .then(|| self.anniversary())
            .flatten();
        for (index, entry) in card.entries.iter().enumerate() {
            if entry.name == Property::Version {
                continue;
            }
            if self.to == Dialect::V4 {
                if let Some(draft) = self.upgraded(index, entry, anniversary.as_ref()) {
                    push(&mut out, draft, self.to);
                }
            } else {
                for draft in self.downgraded(index, entry) {
                    push(&mut out, draft, self.to);
                }
            }
        }
        push(&mut out, fixed("END", "VCARD"), self.to);
        out
    }

    /// Règles communes aux deux sens : paramètres, type de la valeur, date, fichier.
    fn plain(&self, entry: &Entry, name: &Property, written: &str) -> Draft {
        let mut params: Vec<Param> = Vec::with_capacity(entry.params.len() + 2);
        let is_file = entry.name.is_media() || matches!(entry.value, Value::Binary(_));
        for param in &entry.params {
            let rewritten = ["ENCODING", "VALUE", "CHARSET"]
                .iter()
                .any(|name| param.is(name))
                || (is_file && param.is("MEDIATYPE"));
            if !rewritten {
                params.push(param.clone());
            }
        }
        convert_preference(&mut params, self.to);
        let value = match &entry.value {
            Value::Binary(binary) => {
                take_media_types(&entry.name, &mut params);
                binary_params(name, binary, self.to, &mut params);
                entry.value.write(self.to)
            }
            _ => self.plain_value(entry, name, &mut params),
        };
        Draft {
            group: entry.group.clone(),
            name: written.to_string(),
            params,
            value,
        }
    }

    fn plain_value(&self, entry: &Entry, name: &Property, params: &mut Vec<Param>) -> String {
        let from = self.card.dialect;
        let declared = entry
            .param("VALUE")
            .map(|kind| ValueType::parse(kind.trim()));
        let kind = match (&entry.value, declared) {
            // `VALUE` inconnu : gardé, comme la valeur.
            (_, Some(None)) => {
                params.extend(entry.params.iter().filter(|p| p.is("VALUE")).cloned());
                return self.raw_value(entry);
            }
            (Value::Uri(_), _) => ValueType::Uri,
            (Value::Text(_), None) if entry.name == Property::Tz => ValueType::Text,
            (_, Some(Some(kind))) => kind,
            (_, None) => entry.name.default_type(from),
        };
        let mut kind = kind;
        let mut value = Cow::from("");
        match kind {
            ValueType::Date
            | ValueType::DateAndOrTime
            | ValueType::DateTime
            | ValueType::Timestamp => {
                let (text, date_kind) = self.date(entry, name, params);
                value = text.into();
                kind = date_kind;
            }
            ValueType::Uri => {
                if entry.name.is_media() {
                    self.convert_media_param(entry, params);
                } else if let Some((text, shorter)) = self.short_uri(entry) {
                    value = text.into();
                    kind = shorter;
                }
            }
            ValueType::Float if *name == Property::Geo && self.to == Dialect::V4 => {
                if let Some(uri) = entry.value.as_str().and_then(geo_uri) {
                    value = uri.into();
                    kind = ValueType::Uri;
                }
            }
            ValueType::UtcOffset => {
                let basic = entry.value.as_str().and_then(basic_offset);
                if let Some(basic) = basic {
                    value = match self.to {
                        Dialect::V4 => basic.into(),
                        Dialect::Legacy | Dialect::V3 => extended_offset(&basic).into(),
                    };
                }
            }
            ValueType::Text if *name == Property::Uid && self.to == Dialect::V4 => {
                if let Some(uid) = entry.text().filter(|uid| is_uri(uid)) {
                    value = uid.to_string().into();
                    kind = ValueType::Uri;
                }
            }
            _ => {}
        }
        params.extend(declared_type(name, kind, self.to).map(value_param));
        if value.is_empty() {
            return self.raw_value(entry);
        }
        value.into_owned()
    }

    /// Valeur telle que reçue. Celle d'une carte 2.1, ou d'un texte encodé, est réécrite : ses
    /// échappements ne sont pas ceux de la 3.0 et de la 4.0. Une adresse est écrite sans échappement.
    fn raw_value(&self, entry: &Entry) -> String {
        if let Value::Uri(uri) = &entry.value {
            return uri.clone();
        }
        let encoded = entry.params.iter().any(|param| param.is("ENCODING"));
        let source = &self.card.source;
        // Une carte imbriquée (`AGENT`) tient sur les lignes qui suivent la sienne.
        let single = entry.lines.is_some_and(|(first, last)| first == last);
        let line = entry.line().filter(|_| !encoded && single);
        if let Some(content) = line.and_then(|line| source.unfolded(line)) {
            // La forme d'une propriété inconnue n'est pas devinée : ses `;` restent.
            if self.card.dialect != Dialect::Legacy || entry.name.is_extension() {
                let head = Head::split(&content, &Limits::import()).ok().flatten();
                return head.map_or_else(String::new, |head| head.value().to_string());
            }
        }
        match &entry.value {
            Value::Text(text) if entry.name.is_extension() => text.replace('\n', "\\n"),
            value => value.write(self.to),
        }
    }

    /// Date dans la forme de la version, et son type. Une date illisible ou incomplète reste telle
    /// quelle en 3.0.
    fn date(&self, entry: &Entry, name: &Property, params: &mut Vec<Param>) -> (String, ValueType) {
        let default = name.default_type(self.to);
        let raw = entry.value.as_str().unwrap_or_default();
        let Some(mut date) = PartialDate::parse(raw) else {
            return (raw.to_string(), default);
        };
        if self.to == Dialect::V4 {
            if entry.param(OMIT_YEAR).is_some() {
                params.retain(|param| !param.is(OMIT_YEAR));
                if is_yearless(entry, &date) {
                    date.year = None;
                }
            }
            return (date.basic(), default);
        }
        if date.is_yearless() {
            date.year = Some(OMITTED_YEAR);
            params.push(Param::new(OMIT_YEAR, OMITTED_YEAR.to_string()));
        }
        let kind = match (default, date.has_time()) {
            (ValueType::Date, true) => ValueType::DateTime,
            (ValueType::DateTime, false) => ValueType::Date,
            _ => default,
        };
        match date.extended() {
            Some(text) => (text, kind),
            None => (raw.to_string(), default),
        }
    }

    /// `TYPE=JPEG` d'une photo à une adresse ↔ `MEDIATYPE=image/jpeg`.
    fn convert_media_param(&self, entry: &Entry, params: &mut Vec<Param>) {
        let found = take_media_types(&entry.name, params);
        let media_type = entry.param("MEDIATYPE").map(str::to_string).or(found);
        if let Some(media_type) = media_type {
            params.push(match self.to {
                Dialect::V4 => Param::new("MEDIATYPE", media_type),
                Dialect::Legacy | Dialect::V3 => {
                    Param::new("TYPE", media::to_token(&entry.name, &media_type))
                }
            });
        }
    }

    /// `tel:` et `geo:` simples, écrits en 3.0 comme un numéro et deux nombres.
    fn short_uri(&self, entry: &Entry) -> Option<(String, ValueType)> {
        if self.to == Dialect::V4 {
            return None;
        }
        let (scheme, rest) = entry.text()?.split_once(':')?;
        let digits = |c: char| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | '(' | ')');
        match entry.name {
            Property::Tel if scheme.eq_ignore_ascii_case("tel") => (!rest.is_empty()
                && rest.chars().all(digits))
            .then(|| (rest.to_string(), ValueType::PhoneNumber)),
            Property::Geo if scheme.eq_ignore_ascii_case("geo") => {
                let (latitude, longitude) = rest.split_once(',')?;
                (is_number(latitude) && is_number(longitude))
                    .then(|| (format!("{latitude};{longitude}"), ValueType::Float))
            }
            _ => None,
        }
    }

    /// Vers la 3.0 : une propriété peut donner plusieurs lignes.
    fn downgraded(&mut self, index: usize, entry: &Entry) -> Vec<Draft> {
        let card = self.card;
        let absent = |name| card.entry(&name).is_none();
        let value = entry.text().unwrap_or_default();
        match entry.name {
            Property::Kind if value.eq_ignore_ascii_case("org") && absent(Property::XAbShowAs) => {
                let mut draft = self.plain(entry, &Property::XAbShowAs, "X-ABShowAs");
                draft.value = "COMPANY".into();
                vec![draft]
            }
            Property::Kind
                if !value.eq_ignore_ascii_case("org")
                    && absent(Property::XAddressbookserverKind) =>
            {
                let name = Property::XAddressbookserverKind;
                vec![self.plain(entry, &name, name.as_str())]
            }
            Property::Member => {
                let name = Property::XAddressbookserverMember;
                vec![self.plain(entry, &name, name.as_str())]
            }
            Property::Gender if is_gender(&entry.value) && absent(Property::XGender) => {
                vec![self.plain(entry, &Property::XGender, Property::XGender.as_str())]
            }
            Property::Anniversary
                if PartialDate::parse(value).is_some() && self.anniversary_is_alone(index) =>
            {
                let name = Property::XAnniversary;
                let anniversary = self.plain(entry, &name, name.as_str());
                let group = self.new_group();
                let date = Draft {
                    group: Some(group.clone()),
                    name: "X-ABDATE".into(),
                    params: anniversary.params.clone(),
                    value: anniversary.value.clone(),
                };
                vec![anniversary, date, label(group, ANNIVERSARY_LABEL)]
            }
            Property::Related => match relation(entry) {
                Some(text) if entry.group.is_none() => {
                    let group = self.new_group();
                    let mut draft =
                        self.plain(entry, &Property::XAbRelatedNames, "X-ABRELATEDNAMES");
                    draft.group = Some(group.clone());
                    remove_types(&mut draft.params, |kind| !kind.eq_ignore_ascii_case("PREF"));
                    vec![draft, label(group, text)]
                }
                _ => vec![self.unchanged(entry)],
            },
            Property::Adr => {
                let mut address = self.unchanged(entry);
                let Some(text) = entry.param("LABEL") else {
                    return vec![address];
                };
                address.params.retain(|param| !param.is("LABEL"));
                let kinds = address.params.iter().filter(|param| param.is("TYPE"));
                let label = Draft {
                    group: entry.group.clone(),
                    name: Property::Label.as_str().into(),
                    params: kinds.cloned().collect(),
                    value: escaped(text),
                };
                vec![address, label]
            }
            _ => vec![self.unchanged(entry)],
        }
    }

    /// Vers la 4.0. `None` pour une ligne dont le contenu est passé dans une autre.
    fn upgraded(
        &self,
        index: usize,
        entry: &Entry,
        anniversary: Option<&(usize, PartialDate)>,
    ) -> Option<Draft> {
        let absent = |name| self.card.entry(&name).is_none();
        let value = entry.text().unwrap_or_default();
        let renamed = |name: Property| Some(self.plain(entry, &name, name.as_str()));
        match entry.name {
            Property::XAddressbookserverKind if absent(Property::Kind) => renamed(Property::Kind),
            Property::XAbShowAs
                if value.eq_ignore_ascii_case("COMPANY")
                    && absent(Property::Kind)
                    && absent(Property::XAddressbookserverKind) =>
            {
                let mut draft = renamed(Property::Kind)?;
                draft.value = "org".into();
                Some(draft)
            }
            Property::XAddressbookserverMember => renamed(Property::Member),
            Property::XGender if is_gender(&entry.value) && absent(Property::Gender) => {
                renamed(Property::Gender)
            }
            Property::Anniversary | Property::XAnniversary | Property::XAbDate => {
                match (anniversary, self.anniversary_date(entry)) {
                    (Some((first, _)), Some(_)) if *first == index => {
                        let mut draft = renamed(Property::Anniversary)?;
                        if entry.name == Property::XAbDate && self.is_pair(entry) {
                            draft.group = None;
                        }
                        Some(draft)
                    }
                    (Some((_, kept)), Some(date)) if *kept == date => None,
                    _ => Some(self.unchanged(entry)),
                }
            }
            Property::XAbRelatedNames => match self.relation_of_label(entry) {
                Some(kind) => {
                    let mut draft = renamed(Property::Related)?;
                    draft.params.insert(0, Param::new("TYPE", kind));
                    draft.group = None;
                    Some(draft)
                }
                None => Some(self.unchanged(entry)),
            },
            Property::XAbLabel => {
                let consumed = self
                    .partner(entry)
                    .is_some_and(|(position, partner)| match partner.name {
                        Property::XAbRelatedNames => self.relation_of_label(partner).is_some(),
                        Property::XAbDate => {
                            anniversary.zip(self.anniversary_date(partner)).is_some_and(
                                |((first, kept), date)| *first == position || *kept == date,
                            )
                        }
                        _ => false,
                    });
                (!consumed).then(|| self.unchanged(entry))
            }
            Property::Label if self.address_of_label(index).is_some() => None,
            Property::Adr => {
                let mut draft = self.unchanged(entry);
                let label = self.card.entries.get(index + 1);
                let label = label.filter(|_| self.address_of_label(index + 1).is_some());
                if let Some(text) = label.and_then(|label| label.value.as_str()) {
                    draft.params.push(Param::new("LABEL", text));
                }
                Some(draft)
            }
            _ => Some(self.unchanged(entry)),
        }
    }

    /// Propriété où est passé le contenu d'une ligne que [`Self::upgraded`] ne rend pas.
    fn absorber(
        &self,
        index: usize,
        entry: &Entry,
        anniversary: Option<&(usize, PartialDate)>,
    ) -> Option<usize> {
        let anniversary = anniversary.map(|(first, _)| *first);
        match entry.name {
            Property::Label => index.checked_sub(1),
            Property::XAbLabel => match self.partner(entry)? {
                (_, partner) if partner.name == Property::XAbDate => anniversary,
                (position, _) => Some(position),
            },
            _ => anniversary,
        }
    }

    fn unchanged(&self, entry: &Entry) -> Draft {
        self.plain(entry, &entry.name, entry.name.as_str())
    }

    /// Premier nom de groupe libre, de la forme qu'écrit Apple.
    fn new_group(&mut self) -> String {
        loop {
            let group = format!("item{}", self.next_group);
            self.next_group += 1;
            if !self.groups.contains_key(&group) {
                return group;
            }
        }
    }

    /// La carte n'a pas déjà de quoi porter un anniversaire dans la forme de la 3.0.
    fn anniversary_is_alone(&self, index: usize) -> bool {
        let mut others = self.card.entries.iter().enumerate();
        !self.has_anniversary
            && !others.any(|(position, other)| {
                other.name == Property::XAnniversary
                    || (other.name == Property::Anniversary && position < index)
                    || (other.name == Property::XAbDate && self.anniversary_date(other).is_some())
            })
    }

    /// Première date d'anniversaire lisible : la 4.0 n'en admet qu'une.
    fn anniversary(&self) -> Option<(usize, PartialDate)> {
        let mut entries = self.card.entries.iter().enumerate();
        entries.find_map(|(index, entry)| Some((index, self.anniversary_date(entry)?)))
    }

    /// Date d'une propriété d'anniversaire ; `None` pour toute autre.
    fn anniversary_date(&self, entry: &Entry) -> Option<PartialDate> {
        let named = match entry.name {
            Property::Anniversary | Property::XAnniversary => true,
            Property::XAbDate => self.label(entry) == Some(ANNIVERSARY_LABEL),
            _ => false,
        };
        let mut date = named.then(|| PartialDate::parse(entry.text()?))??;
        if is_yearless(entry, &date) {
            date.year = None;
        }
        Some(date)
    }

    /// Relation que nomme le libellé d'un `X-ABRELATEDNAMES`, s'il est seul avec lui dans son
    /// groupe.
    fn relation_of_label(&self, entry: &Entry) -> Option<&'static str> {
        let label = self.label(entry).filter(|_| self.is_pair(entry))?;
        RELATIONS
            .iter()
            .find(|(_, text)| *text == label)
            .map(|(kind, _)| *kind)
    }

    /// Propriétés du groupe de celle-ci, et leur place.
    fn group_of(&self, entry: &Entry) -> impl Iterator<Item = (usize, &'c Entry)> + '_ {
        let group = entry.group.as_deref().map(str::to_ascii_lowercase);
        let places = group.and_then(|group| self.groups.get(&group));
        let entries = &self.card.entries;
        places
            .into_iter()
            .flatten()
            .filter_map(|&place| Some((place, entries.get(place)?)))
    }

    fn label(&self, entry: &Entry) -> Option<&'c str> {
        self.group_of(entry)
            .find(|(_, other)| other.name == Property::XAbLabel)?
            .1
            .text()
    }

    /// Le groupe ne contient que cette propriété et une autre.
    fn is_pair(&self, entry: &Entry) -> bool {
        self.group_of(entry).take(3).count() == 2
    }

    /// Autre membre du groupe d'un libellé, s'il est seul avec lui.
    fn partner(&self, label: &Entry) -> Option<(usize, &'c Entry)> {
        self.group_of(label)
            .find(|(_, other)| other.name != Property::XAbLabel)
            .filter(|_| self.is_pair(label))
    }

    /// Adresse que décrit le `LABEL` placé à `index` : celle qui le précède, si elle a le même
    /// groupe, les mêmes `TYPE`, et pas encore d'étiquette.
    fn address_of_label(&self, index: usize) -> Option<&'c Entry> {
        let label = self.card.entries.get(index)?;
        let address = self.card.entries.get(index.checked_sub(1)?)?;
        let kinds = |entry: &Entry| {
            let mut kinds: Vec<_> = entry.types().map(str::to_ascii_uppercase).collect();
            kinds.sort_unstable();
            kinds
        };
        let only_types = |param: &Param| {
            ["TYPE", "ENCODING", "CHARSET"]
                .iter()
                .any(|name| param.is(name))
        };
        let same = label.name == Property::Label
            && address.name == Property::Adr
            && address.param("LABEL").is_none()
            && label.group == address.group
            && label.params.iter().all(only_types)
            && matches!(label.value, Value::Text(_))
            && kinds(label) == kinds(address);
        same.then_some(address)
    }
}

/// L'année de la date est celle qu'Apple dit d'ignorer.
fn is_yearless(entry: &Entry, date: &PartialDate) -> bool {
    let omitted = entry
        .param(OMIT_YEAR)
        .and_then(|year| year.trim().parse().ok());
    omitted.is_some() && date.year == omitted
}

/// Valeur de la forme de `GENDER` : un sexe d'une lettre, ou aucun, puis un texte (RFC 6350
/// §6.2.7).
fn is_gender(value: &Value) -> bool {
    let Value::Fields(fields) = value else {
        return false;
    };
    let sex = fields.first().and_then(|items| items.first());
    let known = sex.is_some_and(|sex| matches!(sex.as_str(), "" | "M" | "F" | "O" | "N" | "U"));
    known && fields.len() <= 2
}

/// Libellé d'Apple d'un `RELATED` en texte, quand son seul `TYPE` en a un.
fn relation(entry: &Entry) -> Option<&'static str> {
    let mut kinds = entry.types();
    let kind = kinds.next().filter(|_| kinds.next().is_none())?;
    matches!(entry.value, Value::Text(_)).then_some(())?;
    RELATIONS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(kind))
        .map(|(_, label)| *label)
}

/// `TYPE=PREF` ↔ `PREF=1`. Un autre rang n'a pas d'équivalent en 3.0 : gardé tel quel.
fn convert_preference(params: &mut Vec<Param>, to: Dialect) {
    if to == Dialect::V4 {
        if remove_types(params, |kind| kind.eq_ignore_ascii_case("PREF")).is_some()
            && !params.iter().any(|param| param.is("PREF"))
        {
            params.push(Param::new("PREF", "1"));
        }
        return;
    }
    let first = |param: &Param| param.is("PREF") && param.values().iter().any(|v| v.trim() == "1");
    if params.iter().any(first) {
        params.retain(|param| !first(param));
        params.push(Param::new("TYPE", "PREF"));
    }
}

/// Retire des `TYPE` les valeurs voulues, et le paramètre s'il devient vide ; rend la première.
fn remove_types(params: &mut Vec<Param>, wanted: impl Fn(&str) -> bool) -> Option<String> {
    let mut found = None;
    for param in params.iter_mut().filter(|param| param.is("TYPE")) {
        let (removed, kept): (Vec<_>, Vec<_>) = param
            .values()
            .iter()
            .cloned()
            .partition(|kind| wanted(kind));
        if !removed.is_empty() {
            *param = Param::with_values(param.name(), kept);
            found = found.or_else(|| removed.into_iter().next());
        }
    }
    if found.is_some() {
        params.retain(|param| !(param.is("TYPE") && param.values().is_empty()));
    }
    found
}

/// Retire des `TYPE` le format du fichier, et le rend.
fn take_media_types(name: &Property, params: &mut Vec<Param>) -> Option<String> {
    let token = remove_types(params, |kind| media::from_token(name, kind).is_some())?;
    media::from_token(name, &token)
}

/// `latitude;longitude` en adresse `geo:`.
fn geo_uri(text: &str) -> Option<String> {
    let (latitude, longitude) = text.split_once(';')?;
    let (latitude, longitude) = (latitude.trim(), longitude.trim());
    (is_number(latitude) && is_number(longitude)).then(|| format!("geo:{latitude},{longitude}"))
}

fn is_number(text: &str) -> bool {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    digits.starts_with(|c: char| c.is_ascii_digit())
        && digits
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'.')
}

fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    escape_text(&mut out, text);
    out
}

fn fixed(name: &str, value: &str) -> Draft {
    Draft {
        group: None,
        name: name.into(),
        params: Vec::new(),
        value: value.into(),
    }
}

fn label(group: String, text: &str) -> Draft {
    Draft {
        group: Some(group),
        ..fixed("X-ABLabel", text)
    }
}

fn push(out: &mut String, draft: Draft, to: Dialect) {
    let caret: Caret = caret(to);
    let name = match draft.group {
        Some(group) => format!("{group}.{}", draft.name),
        None => draft.name,
    };
    ContentLine::converted(&name, &draft.params, &draft.value, caret).fold_into(out, Newline::CrLf);
    out.push_str(Newline::CrLf.as_str());
}
