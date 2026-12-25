// SPDX-License-Identifier: AGPL-3.0-only
//
// Noms et types par défaut portés de Stalwart 1.1.1 (commit 3adead9),
// crates/calcard/src/icalendar/mod.rs et types.rs.
// SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
// Licence d'origine : AGPL-3.0-only OR LicenseRef-SEL (option AGPL retenue).

//! Noms des composants et des propriétés, types de valeur (RFC 5545, 7808, 7953, 7986, 9073,
//! 9074, 9253). Un nom inconnu est gardé tel qu'écrit.

use std::fmt;

macro_rules! open_names {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $text:tt,)* }) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $(#[doc = concat!("`", $text, "`.")] $variant,)*
            /// Nom inconnu, tel qu'écrit.
            Other(Box<str>),
        }

        impl $name {
            /// Lit un nom, sans casse.
            pub fn parse(name: &str) -> Self {
                hashify::fnc_map_ignore_case!(name.as_bytes(),
                    $($text => Self::$variant,)*
                    _ => Self::Other(Box::from(name)),
                )
            }

            /// Nom normalisé, ou nom inconnu tel qu'écrit.
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $text,)*
                    Self::Other(name) => name,
                }
            }
        }

        /// Un nom inconnu peut venir d'une ligne mal coupée : seule sa longueur est écrite.
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    Self::Other(name) => write!(f, "Other({} octets)", name.len()),
                    known => f.write_str(known.as_str()),
                }
            }
        }
    };
}

macro_rules! closed_names {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $text:tt,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $(#[doc = concat!("`", $text, "`.")] $variant,)*
        }

        impl $name {
            /// Lit un nom, sans casse ; `None` s'il est inconnu.
            pub fn parse(name: &str) -> Option<Self> {
                hashify::fnc_map_ignore_case!(name.as_bytes(),
                    $($text => Some(Self::$variant),)*
                    _ => None,
                )
            }

            /// Nom normalisé.
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)*
                }
            }
        }
    };
}

open_names! {
    /// Sorte de composant.
    ComponentKind {
        VCalendar => "VCALENDAR",
        VEvent => "VEVENT",
        VTodo => "VTODO",
        VJournal => "VJOURNAL",
        VFreeBusy => "VFREEBUSY",
        VTimeZone => "VTIMEZONE",
        VAlarm => "VALARM",
        Standard => "STANDARD",
        Daylight => "DAYLIGHT",
        VAvailability => "VAVAILABILITY",
        Available => "AVAILABLE",
        Participant => "PARTICIPANT",
        VLocation => "VLOCATION",
        VResource => "VRESOURCE",
    }
}

open_names! {
    /// Nom de propriété.
    Property {
        Calscale => "CALSCALE",
        Method => "METHOD",
        Prodid => "PRODID",
        Version => "VERSION",
        Attach => "ATTACH",
        Categories => "CATEGORIES",
        Class => "CLASS",
        Comment => "COMMENT",
        Description => "DESCRIPTION",
        Geo => "GEO",
        Location => "LOCATION",
        PercentComplete => "PERCENT-COMPLETE",
        Priority => "PRIORITY",
        Resources => "RESOURCES",
        Status => "STATUS",
        Summary => "SUMMARY",
        Completed => "COMPLETED",
        Dtend => "DTEND",
        Due => "DUE",
        Dtstart => "DTSTART",
        Duration => "DURATION",
        Freebusy => "FREEBUSY",
        Transp => "TRANSP",
        Tzid => "TZID",
        Tzname => "TZNAME",
        Tzoffsetfrom => "TZOFFSETFROM",
        Tzoffsetto => "TZOFFSETTO",
        Tzurl => "TZURL",
        Attendee => "ATTENDEE",
        Contact => "CONTACT",
        Organizer => "ORGANIZER",
        RecurrenceId => "RECURRENCE-ID",
        RelatedTo => "RELATED-TO",
        Url => "URL",
        Uid => "UID",
        Exdate => "EXDATE",
        Exrule => "EXRULE",
        Rdate => "RDATE",
        Rrule => "RRULE",
        Action => "ACTION",
        Repeat => "REPEAT",
        Trigger => "TRIGGER",
        Created => "CREATED",
        Dtstamp => "DTSTAMP",
        LastModified => "LAST-MODIFIED",
        Sequence => "SEQUENCE",
        RequestStatus => "REQUEST-STATUS",
        Tzuntil => "TZUNTIL",
        TzidAliasOf => "TZID-ALIAS-OF",
        Busytype => "BUSYTYPE",
        Name => "NAME",
        RefreshInterval => "REFRESH-INTERVAL",
        Source => "SOURCE",
        Color => "COLOR",
        Image => "IMAGE",
        Conference => "CONFERENCE",
        CalendarAddress => "CALENDAR-ADDRESS",
        LocationType => "LOCATION-TYPE",
        ParticipantType => "PARTICIPANT-TYPE",
        ResourceType => "RESOURCE-TYPE",
        StructuredData => "STRUCTURED-DATA",
        StyledDescription => "STYLED-DESCRIPTION",
        Acknowledged => "ACKNOWLEDGED",
        Proximity => "PROXIMITY",
        Concept => "CONCEPT",
        Link => "LINK",
        Refid => "REFID",
    }
}

closed_names! {
    /// Type de valeur (paramètre `VALUE`).
    ValueType {
        Binary => "BINARY",
        Boolean => "BOOLEAN",
        CalAddress => "CAL-ADDRESS",
        Date => "DATE",
        DateTime => "DATE-TIME",
        Duration => "DURATION",
        Float => "FLOAT",
        Integer => "INTEGER",
        Period => "PERIOD",
        Recur => "RECUR",
        Text => "TEXT",
        Time => "TIME",
        Uid => "UID",
        Uri => "URI",
        UtcOffset => "UTC-OFFSET",
        XmlReference => "XML-REFERENCE",
    }
}

closed_names! {
    /// Statut d'un événement, d'une tâche ou d'une note (RFC 5545 §3.8.1.11).
    Status {
        Tentative => "TENTATIVE",
        Confirmed => "CONFIRMED",
        Cancelled => "CANCELLED",
        NeedsAction => "NEEDS-ACTION",
        Completed => "COMPLETED",
        InProcess => "IN-PROCESS",
        Draft => "DRAFT",
        Final => "FINAL",
    }
}

closed_names! {
    /// Confidentialité (RFC 5545 §3.8.1.3), de la moins à la plus restrictive.
    #[derive(PartialOrd, Ord)]
    Classification {
        Public => "PUBLIC",
        Private => "PRIVATE",
        Confidential => "CONFIDENTIAL",
    }
}

impl Property {
    /// Type des valeurs quand `VALUE` est absent.
    pub(crate) fn default_type(&self) -> ValueType {
        match self {
            Self::Attach
            | Self::Tzurl
            | Self::Url
            | Self::Source
            | Self::Image
            | Self::Conference
            | Self::Concept
            | Self::Link => ValueType::Uri,
            Self::Attendee | Self::Organizer | Self::CalendarAddress => ValueType::CalAddress,
            Self::Geo => ValueType::Float,
            Self::PercentComplete | Self::Priority | Self::Repeat | Self::Sequence => {
                ValueType::Integer
            }
            Self::Completed
            | Self::Dtend
            | Self::Due
            | Self::Dtstart
            | Self::RecurrenceId
            | Self::Exdate
            | Self::Rdate
            | Self::Created
            | Self::Dtstamp
            | Self::LastModified
            | Self::Tzuntil
            | Self::Acknowledged => ValueType::DateTime,
            Self::Duration | Self::Trigger | Self::RefreshInterval => ValueType::Duration,
            Self::Freebusy => ValueType::Period,
            Self::Tzoffsetfrom | Self::Tzoffsetto => ValueType::UtcOffset,
            Self::Exrule | Self::Rrule => ValueType::Recur,
            _ => ValueType::Text,
        }
    }

    /// Séparateur des valeurs, si la propriété en porte plusieurs.
    pub(crate) fn separator(&self) -> Option<char> {
        match self {
            Self::Categories
            | Self::Resources
            | Self::Freebusy
            | Self::Exdate
            | Self::Rdate
            | Self::LocationType => Some(','),
            Self::Geo | Self::RequestStatus => Some(';'),
            _ => None,
        }
    }

    /// Propriété permise une seule fois dans tout composant qui l'accepte.
    pub(crate) fn is_single(&self) -> bool {
        matches!(
            self,
            Self::Calscale
                | Self::Method
                | Self::Prodid
                | Self::Version
                | Self::Class
                | Self::Geo
                | Self::PercentComplete
                | Self::Priority
                | Self::Status
                | Self::Summary
                | Self::Completed
                | Self::Dtend
                | Self::Due
                | Self::Dtstart
                | Self::Duration
                | Self::Transp
                | Self::Tzid
                | Self::Tzoffsetfrom
                | Self::Tzoffsetto
                | Self::Organizer
                | Self::RecurrenceId
                | Self::Url
                | Self::Uid
                | Self::Action
                | Self::Repeat
                | Self::Trigger
                | Self::Created
                | Self::Dtstamp
                | Self::LastModified
                | Self::Sequence
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_ignore_case_and_unknown_ones_are_kept() {
        assert_eq!(Property::parse("dtStart"), Property::Dtstart);
        assert_eq!(Property::parse("X-Truc").as_str(), "X-Truc");
        assert_eq!(ComponentKind::parse("vevent"), ComponentKind::VEvent);
        assert_eq!(ValueType::parse("date-time"), Some(ValueType::DateTime));
        assert_eq!(Status::parse("X-FAIT"), None);
        assert_eq!(
            format!("{:?}", Property::parse("Secret")),
            "Other(6 octets)"
        );
    }
}
