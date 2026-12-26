// SPDX-License-Identifier: AGPL-3.0-only
//
// Noms et types par défaut portés de Stalwart 1.1.1 (commit 3adead9),
// crates/calcard/src/vcard/types.rs. Types par défaut de la 3.0 et noms d'Apple ajoutés.
// SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
// Licence d'origine : AGPL-3.0-only OR LicenseRef-SEL (option AGPL retenue).

//! Noms des propriétés et types de valeur (RFC 6350, 2426, 2739, 4770, 6474, 6715, 8605, 9554, et
//! extensions d'Apple). Un nom inconnu est gardé tel qu'écrit.

use crate::names::{closed_names, open_names};

open_names! {
    /// Nom de propriété d'une carte, sans son groupe.
    Property {
        Version => "VERSION",
        Source => "SOURCE",
        Kind => "KIND",
        Xml => "XML",
        Fn => "FN",
        N => "N",
        Nickname => "NICKNAME",
        Photo => "PHOTO",
        Bday => "BDAY",
        Anniversary => "ANNIVERSARY",
        Gender => "GENDER",
        Adr => "ADR",
        Label => "LABEL",
        Tel => "TEL",
        Email => "EMAIL",
        Impp => "IMPP",
        Lang => "LANG",
        Tz => "TZ",
        Geo => "GEO",
        Title => "TITLE",
        Role => "ROLE",
        Logo => "LOGO",
        Org => "ORG",
        Member => "MEMBER",
        Related => "RELATED",
        Agent => "AGENT",
        Categories => "CATEGORIES",
        Note => "NOTE",
        Prodid => "PRODID",
        Rev => "REV",
        Sound => "SOUND",
        Uid => "UID",
        Clientpidmap => "CLIENTPIDMAP",
        Url => "URL",
        Key => "KEY",
        Fburl => "FBURL",
        Caladruri => "CALADRURI",
        Caluri => "CALURI",
        Birthplace => "BIRTHPLACE",
        Deathplace => "DEATHPLACE",
        Deathdate => "DEATHDATE",
        Expertise => "EXPERTISE",
        Hobby => "HOBBY",
        Interest => "INTEREST",
        OrgDirectory => "ORG-DIRECTORY",
        ContactUri => "CONTACT-URI",
        Created => "CREATED",
        Gramgender => "GRAMGENDER",
        Language => "LANGUAGE",
        Pronouns => "PRONOUNS",
        Socialprofile => "SOCIALPROFILE",
        XAbLabel => "X-ABLABEL",
        XAbDate => "X-ABDATE",
        XAbRelatedNames => "X-ABRELATEDNAMES",
        XAbShowAs => "X-ABSHOWAS",
        XAddressbookserverKind => "X-ADDRESSBOOKSERVER-KIND",
        XAddressbookserverMember => "X-ADDRESSBOOKSERVER-MEMBER",
        XAnniversary => "X-ANNIVERSARY",
        XGender => "X-GENDER",
    }
}

closed_names! {
    /// Type de valeur (paramètre `VALUE`).
    ValueType {
        Binary => "BINARY",
        Boolean => "BOOLEAN",
        Date => "DATE",
        DateAndOrTime => "DATE-AND-OR-TIME",
        DateTime => "DATE-TIME",
        Float => "FLOAT",
        Integer => "INTEGER",
        LanguageTag => "LANGUAGE-TAG",
        PhoneNumber => "PHONE-NUMBER",
        Text => "TEXT",
        Time => "TIME",
        Timestamp => "TIMESTAMP",
        Uri => "URI",
        UtcOffset => "UTC-OFFSET",
        VCard => "VCARD",
    }
}

/// Version selon laquelle une carte est lue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Dialect {
    /// vCard 2.1.
    Legacy,
    /// vCard 3.0.
    V3,
    /// vCard 4.0.
    V4,
}

/// Forme d'une valeur de texte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    /// Un texte.
    Single,
    /// Textes séparés par des virgules.
    List,
    /// Champs séparés par des points-virgules.
    Fields,
    /// Champs séparés par des points-virgules, chacun fait de textes séparés par des virgules.
    FieldsOfLists,
}

impl Property {
    /// Type des valeurs quand `VALUE` est absent.
    pub(super) fn default_type(&self, dialect: Dialect) -> ValueType {
        let v4 = dialect == Dialect::V4;
        match self {
            Self::Photo | Self::Logo | Self::Sound | Self::Key if !v4 => ValueType::Binary,
            Self::Uid if !v4 => ValueType::Text,
            Self::Tel if !v4 => ValueType::PhoneNumber,
            Self::Tz if !v4 => ValueType::UtcOffset,
            Self::Geo if !v4 => ValueType::Float,
            Self::Bday if !v4 => ValueType::Date,
            Self::Rev if !v4 => ValueType::DateTime,
            Self::Source
            | Self::Photo
            | Self::Logo
            | Self::Sound
            | Self::Key
            | Self::Uid
            | Self::Geo
            | Self::Impp
            | Self::Member
            | Self::Related
            | Self::Url
            | Self::Fburl
            | Self::Caladruri
            | Self::Caluri
            | Self::OrgDirectory
            | Self::ContactUri
            | Self::Socialprofile
            | Self::XAddressbookserverMember => ValueType::Uri,
            Self::Bday
            | Self::Anniversary
            | Self::Deathdate
            | Self::XAnniversary
            | Self::XAbDate => ValueType::DateAndOrTime,
            Self::Rev | Self::Created => ValueType::Timestamp,
            Self::Lang | Self::Language => ValueType::LanguageTag,
            _ => ValueType::Text,
        }
    }

    /// Forme de la valeur quand c'est un texte. La 2.1 n'a pas de listes à virgules dans `N` et
    /// `ADR`.
    pub(super) fn shape(&self, dialect: Dialect) -> Shape {
        match self {
            Self::Nickname | Self::Categories => Shape::List,
            Self::N | Self::Adr if dialect != Dialect::Legacy => Shape::FieldsOfLists,
            Self::N | Self::Adr | Self::Org | Self::Gender | Self::XGender | Self::Clientpidmap => {
                Shape::Fields
            }
            _ => Shape::Single,
        }
    }

    /// Propriété de cardinalité `*1` dans la 4.0.
    pub(super) fn is_single(&self) -> bool {
        matches!(
            self,
            Self::Version
                | Self::Kind
                | Self::N
                | Self::Bday
                | Self::Anniversary
                | Self::Gender
                | Self::Prodid
                | Self::Rev
                | Self::Uid
        )
    }

    /// Propriété hors des normes, dont la forme n'est pas connue.
    pub(super) fn is_extension(&self) -> bool {
        matches!(self, Self::Other(_))
    }

    /// Propriété qui porte un fichier : image, son, clé.
    pub(super) fn is_media(&self) -> bool {
        matches!(self, Self::Photo | Self::Logo | Self::Sound | Self::Key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_ignore_case_and_unknown_ones_are_kept() {
        assert_eq!(Property::parse("X-ABLabel"), Property::XAbLabel);
        assert_eq!(Property::parse("tel"), Property::Tel);
        assert_eq!(Property::parse("X-Truc").as_str(), "X-Truc");
        assert_eq!(ValueType::parse("Uri"), Some(ValueType::Uri));
    }
}
