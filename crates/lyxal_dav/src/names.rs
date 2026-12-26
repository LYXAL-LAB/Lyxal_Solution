// SPDX-License-Identifier: AGPL-3.0-only

//! Listes de noms lus sans casse, communes à iCalendar et à vCard (écrit pour Lyxal ; recherche par
//! `hashify`, comme `calcard`).

/// Liste ouverte : un nom inconnu est gardé tel qu'écrit.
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
        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    Self::Other(name) => write!(f, "Other({} octets)", name.len()),
                    known => f.write_str(known.as_str()),
                }
            }
        }
    };
}

/// Liste fermée : un nom inconnu n'est pas lu.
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

pub(crate) use {closed_names, open_names};
