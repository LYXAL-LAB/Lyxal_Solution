// SPDX-License-Identifier: AGPL-3.0-only

//! Identifiants de contenus (`blobId`). Opaques pour le client, ils disent au serveur où lire,
//! jamais qui a le droit de lire : l'appelant contrôle le compte à chaque fois.
//!
//! * `M<message>` : message entier ;
//! * `U<téléversement>` : contenu téléversé ;
//! * `S<version>_<script>` : texte d'un script Sieve. La version en fait un contenu immuable : un
//!   texte remplacé laisse un ancien `blobId` introuvable ;
//! * `P<chemin>_<contenant>` : partie décodée d'un message, lui-même `M…` ou `U…`. Le chemin est
//!   celui des parties d'IMAP (`1`, `2-1`) : la partie 1 du message joint en partie 2 est `2-1`.

use std::fmt;

use crate::jmap::core::types::Id;

/// Numéros d'un chemin de partie au plus.
pub const MAX_PART_PATH: usize = 64;

/// Contenant : message rangé, contenu téléversé ou script.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum BlobSource {
    /// Message (`email_id`).
    Email(Id),
    /// Contenu téléversé.
    Upload(Id),
    /// Script Sieve à une version de son texte ; n'a pas de parties.
    Sieve {
        /// Script.
        script: Id,
        /// Version du texte.
        version: u32,
    },
}

/// Contenu désigné.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BlobRef {
    /// Contenant.
    pub source: BlobSource,
    /// Partie à décoder ; vide pour le contenant entier.
    pub part: PartPath,
}

/// Chemin d'une partie : numéros comptés à partir de 1, vide pour le message entier.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct PartPath(Vec<u16>);

impl PartPath {
    /// Chemin de la partie `number` de celle-ci. `None` au-delà de [`MAX_PART_PATH`] numéros.
    pub fn child(&self, number: u16) -> Option<Self> {
        if self.0.len() >= MAX_PART_PATH || number == 0 {
            return None;
        }
        let mut path = Vec::with_capacity(self.0.len() + 1);
        path.extend_from_slice(&self.0);
        path.push(number);
        Some(Self(path))
    }

    /// Chemin relatif suivi de celui-ci : une partie d'un message joint.
    pub fn join(&self, inner: &Self) -> Option<Self> {
        (self.0.len() + inner.0.len() <= MAX_PART_PATH)
            .then(|| Self(self.0.iter().chain(&inner.0).copied().collect()))
    }

    /// Numéros du chemin.
    pub fn numbers(&self) -> &[u16] {
        &self.0
    }

    /// Lit un chemin écrit par `Display`.
    fn parse(text: &str) -> Option<Self> {
        let path = text
            .split('-')
            .take(MAX_PART_PATH + 1)
            .map(|number| {
                let canonical = number.starts_with(|c: char| matches!(c, '1'..='9'))
                    && number.bytes().all(|byte| byte.is_ascii_digit());
                canonical.then(|| number.parse().ok()).flatten()
            })
            .collect::<Option<Vec<u16>>>()?;
        (path.len() <= MAX_PART_PATH).then_some(Self(path))
    }
}

/// `1-2` : forme d'un `partId`, sans caractère à échapper dans un pointeur ni dans un `Id`.
impl fmt::Display for PartPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, number) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str("-")?;
            }
            write!(f, "{number}")?;
        }
        Ok(())
    }
}

impl BlobRef {
    /// Contenant entier.
    pub fn whole(source: BlobSource) -> Self {
        Self {
            source,
            part: PartPath::default(),
        }
    }

    /// Lit un `blobId` ; `None` s'il n'a pas été écrit par [`BlobRef::id`] : le contenu est
    /// introuvable.
    pub fn parse(id: &Id) -> Option<Self> {
        let (part, source) = match id.as_str().strip_prefix('P') {
            Some(rest) => {
                let (path, source) = rest.split_once('_')?;
                (PartPath::parse(path)?, source)
            }
            None => (PartPath::default(), id.as_str()),
        };
        if let Some(script) = source.strip_prefix('S') {
            let (number, script) = script.split_once('_')?;
            let version: u32 = number.parse().ok()?;
            let written = version > 0 && version.to_string() == number && part.0.is_empty();
            let script = Id::new(script).filter(|_| written)?;
            return Some(Self::whole(BlobSource::Sieve { script, version }));
        }
        let source = if let Some(email) = source.strip_prefix('M') {
            BlobSource::Email(Id::new(email)?)
        } else {
            BlobSource::Upload(Id::new(source.strip_prefix('U')?)?)
        };
        Some(Self { source, part })
    }

    /// `blobId` ; `None` s'il dépasse 255 caractères.
    pub fn id(&self) -> Option<Id> {
        let source = match &self.source {
            BlobSource::Email(id) => format!("M{id}"),
            BlobSource::Upload(id) => format!("U{id}"),
            BlobSource::Sieve { script, version } => format!("S{version}_{script}"),
        };
        Id::new(if self.part.0.is_empty() {
            source
        } else {
            format!("P{}_{source}", self.part)
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn id(text: &str) -> Id {
        Id::new(text).unwrap()
    }

    #[test]
    fn relit_ce_qu_il_ecrit() {
        let part = PartPath::default().child(2).unwrap().child(1).unwrap();
        for (blob, text) in [
            (BlobRef::whole(BlobSource::Email(id("a_b"))), "Ma_b"),
            (BlobRef::whole(BlobSource::Upload(id("9"))), "U9"),
            (
                BlobRef::whole(BlobSource::Sieve {
                    script: id("a_b"),
                    version: 12,
                }),
                "S12_a_b",
            ),
            (
                BlobRef {
                    source: BlobSource::Email(id("1_2-3")),
                    part: part.clone(),
                },
                "P2-1_M1_2-3",
            ),
            (
                BlobRef {
                    source: BlobSource::Upload(id("x")),
                    part,
                },
                "P2-1_Ux",
            ),
        ] {
            assert_eq!(blob.id(), Some(id(text)));
            assert_eq!(BlobRef::parse(&id(text)), Some(blob));
        }
    }

    #[test]
    fn refuse_toute_autre_ecriture() {
        for text in [
            "x",
            "M",
            "U",
            "P",
            "P1",
            "P1_",
            "P1_M",
            "P_Mx",
            "P0_Mx",
            "P01_Mx",
            "P1-_Mx",
            "P-1_Mx",
            "P65536_Mx",
            "P1_P1_Mx",
            "Gabc",
            "S7",
            "S_x",
            "S0_x",
            "S07_x",
            "S7_",
            "S4294967296_x",
            "P1_S7_x",
        ] {
            assert_eq!(BlobRef::parse(&id(text)), None, "{text}");
        }
        let long = format!("P{}1_Mx", "1-".repeat(MAX_PART_PATH));
        assert_eq!(BlobRef::parse(&id(&long)), None);
        assert_eq!(
            BlobRef::whole(BlobSource::Email(id(&"a".repeat(255)))).id(),
            None
        );
    }

    #[test]
    fn suit_un_message_joint() {
        let outer = PartPath::default().child(2).unwrap();
        let inner = PartPath::default().child(1).unwrap();
        assert_eq!(outer.join(&inner).unwrap().numbers(), [2, 1]);
        assert_eq!(outer.child(0), None);
    }
}
