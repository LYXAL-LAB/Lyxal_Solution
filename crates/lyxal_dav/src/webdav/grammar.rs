// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/dav-proto/src/parser/mod.rs (lecture d'un corps
// élément par élément). Réécrit pour Lyxal : bornes, éléments répétés ou absents refusés.

//! Lecture d'un corps de requête, élément par élément.

use super::{
    addressbook::CardData,
    calendar::CalendarData,
    error::{DavLimit, DavRequestError},
};
use crate::xml::{XmlEvent, XmlLimits, XmlName, XmlNamespace, XmlReader, XmlStart, XmlValue};

type Result<T> = std::result::Result<T, DavRequestError>;

const MIB: usize = 1024 * 1024;

/// Bornes d'une requête, appliquées pendant la lecture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DavLimits {
    /// Bornes du document XML.
    pub xml: XmlLimits,
    /// Propriétés nommées, imbriquées comprises. Une collection en rend autant par membre : c'est
    /// cette borne, avec la suivante, qui empêche une requête de demander une réponse immense.
    pub max_properties: usize,
    /// Octets de leurs noms et de leurs espaces de noms, en tout.
    pub max_name_bytes: usize,
    /// Adresses d'une lecture groupée.
    pub max_addresses: usize,
    /// Imbrication de `expand-property`.
    pub max_expansion_depth: usize,
}

/// 256 propriétés, dont les noms tiennent en 32 Kio, 5 000 adresses, 4 niveaux d'expansion.
impl Default for DavLimits {
    fn default() -> Self {
        Self {
            xml: XmlLimits::default(),
            max_properties: 256,
            max_name_bytes: 32 * 1024,
            max_addresses: 5_000,
            max_expansion_depth: 4,
        }
    }
}

impl DavLimits {
    /// Mémoire que peut demander la lecture d'un corps de cette taille, sans compter le corps :
    /// 48 fois sa taille, 20 Mio au plus (mesuré sur les pires documents). À réserver **avant**
    /// de lire.
    pub fn memory_for(&self, body_bytes: usize) -> usize {
        body_bytes
            .min(self.xml.max_input_bytes)
            .saturating_mul(48)
            .min(20 * MIB)
    }
}

/// Propriété demandée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestedProperty {
    /// Nom.
    pub name: XmlName,
    /// Pour `calendar-data` et `address-data` seulement : la partie ou la version à rendre.
    pub detail: Option<PropertyDetail>,
}

/// Forme demandée d'un texte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyDetail {
    /// `calendar-data`.
    Calendar(CalendarData),
    /// `address-data`.
    Address(CardData),
}

/// Nom de l'espace `DAV:`.
pub(super) fn dav(local: &'static str) -> XmlName {
    XmlName::new(XmlNamespace::Dav, local)
}

/// Corps en cours de lecture.
pub(super) struct Body<'x> {
    reader: XmlReader<'x>,
    pub(super) limits: &'x DavLimits,
    properties: usize,
    name_bytes: usize,
}

impl<'x> Body<'x> {
    /// Ouvre le document ; rend aussi sa racine.
    pub(super) fn open(body: &'x [u8], limits: &'x DavLimits) -> Result<(Self, XmlStart)> {
        let mut body = Self {
            reader: XmlReader::new(body, limits.xml.clone())?,
            limits,
            properties: 0,
            name_bytes: 0,
        };
        match body.reader.next()? {
            Some(XmlEvent::Start(root)) => Ok((body, root)),
            _ => Err(body.refused()),
        }
    }

    /// Lit la suite du document, qui doit être finie.
    pub(super) fn close(mut self) -> Result<()> {
        match self.reader.next()? {
            None => Ok(()),
            Some(_) => Err(self.refused()),
        }
    }

    pub(super) fn refused(&self) -> DavRequestError {
        DavRequestError::Grammar {
            line: self.reader.line(),
        }
    }

    /// Enfant suivant de l'élément ouvert ; `None` à sa fin. Un texte entre deux éléments est
    /// refusé.
    pub(super) fn child(&mut self) -> Result<Option<XmlStart>> {
        loop {
            match self.reader.next()? {
                Some(XmlEvent::Start(start)) => return Ok(Some(start)),
                Some(XmlEvent::Text(text)) if text.trim().is_empty() => {}
                Some(XmlEvent::Text(_)) => return Err(self.refused()),
                Some(XmlEvent::End) | None => return Ok(None),
            }
        }
    }

    /// Passe l'élément ouvert en dernier : inconnu, ou vide par définition.
    pub(super) fn skip(&mut self) -> Result<()> {
        Ok(self.reader.skip_element()?)
    }

    /// Texte de l'élément ouvert en dernier, sans les espaces du début et de la fin.
    pub(super) fn text(&mut self) -> Result<String> {
        let mut all = String::new();
        loop {
            match self.reader.next()? {
                Some(XmlEvent::Start(_)) => self.skip()?,
                Some(XmlEvent::Text(text)) => all.push_str(&text),
                Some(XmlEvent::End) | None => return Ok(all.trim().to_string()),
            }
        }
    }

    /// Compte une propriété nommée.
    pub(super) fn count_property(&mut self, name: &XmlName) -> Result<()> {
        self.properties += 1;
        self.name_bytes += name.local().len() + name.namespace().uri().len();
        if self.properties > self.limits.max_properties
            || self.name_bytes > self.limits.max_name_bytes
        {
            return Err(DavRequestError::TooLarge(DavLimit::Properties));
        }
        Ok(())
    }

    /// Propriétés demandées par l'élément ouvert (`prop`, `include`), chacune une fois.
    pub(super) fn requested(&mut self) -> Result<Vec<RequestedProperty>> {
        let mut found: Vec<RequestedProperty> = Vec::new();
        while let Some(start) = self.child()? {
            self.count_property(&start.name)?;
            let name = start.name.clone();
            let detail = if name.is(&XmlNamespace::CalDav, "calendar-data") {
                let data = CalendarData::read(&self.value(start)?)?;
                Some(PropertyDetail::Calendar(data))
            } else if name.is(&XmlNamespace::CardDav, "address-data") {
                let data = CardData::read(&self.value(start)?)?;
                Some(PropertyDetail::Address(data))
            } else {
                self.skip()?;
                None
            };
            if !found.iter().any(|property| property.name == name) {
                found.push(RequestedProperty { name, detail });
            }
        }
        Ok(found)
    }

    /// Propriétés entières de l'élément ouvert (`prop` d'une écriture), dans l'ordre.
    pub(super) fn values(&mut self) -> Result<Vec<XmlValue>> {
        let mut found = Vec::new();
        while let Some(start) = self.child()? {
            self.count_property(&start.name)?;
            found.push(self.value(start)?);
        }
        Ok(found)
    }

    /// Lit l'élément ouvert en dernier, avec tout son contenu.
    pub(super) fn value(&mut self, start: XmlStart) -> Result<XmlValue> {
        Ok(self.reader.read_value(start)?)
    }

    /// Range l'élément lu ; refuse s'il est déjà là.
    pub(super) fn once<T>(&self, slot: &mut Option<T>, value: T) -> Result<()> {
        match slot.replace(value) {
            None => Ok(()),
            Some(_) => Err(self.refused()),
        }
    }

    /// Refuse un élément obligatoire absent.
    pub(super) fn required<T>(&self, value: Option<T>) -> Result<T> {
        value.ok_or_else(|| self.refused())
    }
}
