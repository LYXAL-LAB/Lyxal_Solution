// SPDX-License-Identifier: AGPL-3.0-only

//! En-tête `If` (RFC 4918 §10.4 ; écrit pour Lyxal).

use super::{
    error::{DavHeader, DavLimit, DavRequestError},
    etag::ETag,
    path::{PathError, ResourcePath},
};
use std::fmt;

const MAX_CONDITIONS: usize = 64;
const MAX_TOKEN_BYTES: usize = 1024;
const SPACES: [char; 2] = [' ', '\t'];

/// En-tête `If` : des listes de conditions, dont une au moins doit être vraie en entier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IfHeader {
    lists: Vec<IfList>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct IfList {
    target: Target,
    /// État, et s'il est attendu (`false` après `Not`).
    conditions: Vec<(IfState, bool)>,
}

/// Ressource sur laquelle porte une liste.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Target {
    /// Celle de la requête.
    Request,
    /// Celle que nomme la liste.
    Path(ResourcePath),
    /// Sur un autre serveur : dans aucun état connu.
    Elsewhere,
}

/// État attendu.
#[derive(Clone, PartialEq, Eq)]
pub enum IfState {
    /// Jeton (`sync-token`, verrou…), tel qu'écrit.
    Token(String),
    /// `ETag`.
    ETag(ETag),
}

impl fmt::Debug for IfState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token(token) => write!(f, "Token({} octets)", token.len()),
            Self::ETag(tag) => tag.fmt(f),
        }
    }
}

impl IfHeader {
    pub(super) fn parse(value: &str, authority: &str) -> Result<Self, DavRequestError> {
        let bad = || DavRequestError::Header(DavHeader::If);
        let mut rest = value.trim_matches(SPACES);
        let tagged = rest.starts_with('<');
        let mut target = Target::Request;
        let mut lists: Vec<IfList> = Vec::new();
        let mut count = 0;
        // Une étiquette attend encore sa première liste.
        let mut unused = false;
        while !rest.is_empty() {
            if let Some(after) = rest.strip_prefix('<') {
                if !tagged || unused {
                    return Err(bad());
                }
                let (address, after) = after.split_once('>').ok_or_else(bad)?;
                target = match ResourcePath::resolve(address, authority) {
                    Ok(path) => Target::Path(path),
                    Err(PathError::OtherServer) => Target::Elsewhere,
                    Err(PathError::Invalid) => return Err(bad()),
                };
                unused = true;
                rest = after.trim_start_matches(SPACES);
                continue;
            }
            rest = rest.strip_prefix('(').ok_or_else(bad)?;
            let mut conditions = Vec::new();
            loop {
                rest = rest.trim_start_matches(SPACES);
                if let Some(after) = rest.strip_prefix(')') {
                    rest = after.trim_start_matches(SPACES);
                    break;
                }
                count += 1;
                if count > MAX_CONDITIONS {
                    return Err(DavRequestError::TooLarge(DavLimit::Conditions));
                }
                let expected = match rest.split_at_checked(3) {
                    Some((word, after)) if word.eq_ignore_ascii_case("not") => {
                        rest = after.trim_start_matches(SPACES);
                        false
                    }
                    _ => true,
                };
                let (state, after) = read_state(rest).ok_or_else(bad)?;
                conditions.push((state, expected));
                rest = after;
            }
            if conditions.is_empty() {
                return Err(bad());
            }
            unused = false;
            lists.push(IfList {
                target: target.clone(),
                conditions,
            });
        }
        if lists.is_empty() || unused {
            return Err(bad());
        }
        Ok(Self { lists })
    }

    /// États à connaître avant [`IfHeader::holds`], dans l'ordre de l'en-tête, chacun avec sa
    /// ressource : `None` pour celle de la requête.
    pub fn states(&self) -> impl Iterator<Item = (Option<&ResourcePath>, &IfState)> {
        self.lists.iter().flat_map(|list| {
            let target = list.target();
            let states = list.conditions.iter();
            states.filter_map(move |(state, _)| Some((target?, state)))
        })
    }

    /// Vrai si une liste est vraie en entier ; sinon `412`. `matches` dit si la ressource est dans
    /// cet état : jamais, si elle n'existe pas.
    pub fn holds(&self, mut matches: impl FnMut(Option<&ResourcePath>, &IfState) -> bool) -> bool {
        self.lists.iter().any(|list| {
            let target = list.target();
            let mut conditions = list.conditions.iter();
            conditions.all(|(state, expected)| {
                target.is_some_and(|target| matches(target, state)) == *expected
            })
        })
    }
}

impl IfList {
    /// `None` si la ressource est sur un autre serveur.
    fn target(&self) -> Option<Option<&ResourcePath>> {
        match &self.target {
            Target::Request => Some(None),
            Target::Path(path) => Some(Some(path)),
            Target::Elsewhere => None,
        }
    }
}

/// `<jeton>` ou `["etag"]`, et ce qui suit.
fn read_state(text: &str) -> Option<(IfState, &str)> {
    if let Some(text) = text.strip_prefix('<') {
        let (token, rest) = text.split_once('>')?;
        let valid = token.contains(':')
            && token.len() <= MAX_TOKEN_BYTES
            && !token.contains(|c: char| c == ' ' || c.is_control());
        return valid.then(|| (IfState::Token(token.to_string()), rest));
    }
    let (tag, rest) = ETag::read(text.strip_prefix('[')?)?;
    Some((IfState::ETag(tag), rest.strip_prefix(']')?))
}
