// SPDX-License-Identifier: AGPL-3.0-only

//! Ce que les magasins rangent de la même façon : jeton d'une collection, propriétés inconnues.

use crate::xml::{XmlEvent, XmlLimits, XmlName, XmlNamespace, XmlReader, XmlValue, XmlWriter};
use std::fmt;

/// Jeton de synchronisation sans le préfixe du moteur, et valeur d'un `ETag` :
/// `<époque>-<numéro>` ; un jeton de page y ajoute la borne haute de la première page, et `i`
/// pendant une première synchronisation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreToken {
    /// Époque de la base.
    pub epoch: String,
    /// Numéro atteint.
    pub seq: i64,
    /// Borne haute d'une synchronisation en plusieurs pages.
    pub until: Option<i64>,
    /// Première synchronisation, en plusieurs pages.
    pub initial: bool,
}

impl StoreToken {
    /// État atteint.
    pub fn new(epoch: &str, seq: i64) -> Self {
        Self {
            epoch: epoch.to_string(),
            seq,
            until: None,
            initial: false,
        }
    }

    /// Lit un jeton ; `None` s'il n'en est pas un.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('-');
        let epoch = parts.next().filter(|epoch| !epoch.is_empty())?;
        let mut token = Self::new(epoch, parts.next()?.parse().ok()?);
        token.until = parts.next().map(str::parse).transpose().ok()?;
        token.initial = match parts.next() {
            None => false,
            Some("i") => true,
            Some(_) => return None,
        };
        parts.next().is_none().then_some(token)
    }
}

impl fmt::Display for StoreToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.epoch, self.seq)?;
        if let Some(until) = self.until {
            write!(f, "-{until}{}", if self.initial { "-i" } else { "" })?;
        }
        Ok(())
    }
}

/// Nom rangé d'une propriété : `{espace}nom`.
pub fn stored_name(name: &XmlName) -> String {
    format!("{{{}}}{}", name.namespace().uri(), name.local())
}

/// Nom d'une propriété rangée par [`stored_name`].
pub fn read_stored_name(name: &str) -> Option<XmlName> {
    let (namespace, local) = name.strip_prefix('{')?.split_once('}')?;
    let namespace = XmlNamespace::from_uri(namespace);
    Some(XmlName::new(namespace, local.to_string()))
}

/// Élément rangé d'une propriété ; `None` s'il ne peut pas s'écrire.
pub fn stored_value(value: &XmlValue) -> Option<String> {
    let mut xml = XmlWriter::fragment(String::new());
    xml.value(value).ok()?;
    xml.finish().ok()
}

/// Élément rangé par [`stored_value`].
pub fn read_stored_value(text: &str) -> Option<XmlValue> {
    let mut reader = XmlReader::new(text.as_bytes(), XmlLimits::default()).ok()?;
    match reader.next().ok()? {
        Some(XmlEvent::Start(start)) => reader.read_value(start).ok(),
        _ => None,
    }
}
