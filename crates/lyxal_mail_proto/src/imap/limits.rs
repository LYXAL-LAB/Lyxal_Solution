// SPDX-License-Identifier: AGPL-3.0-only

//! Bornes de la syntaxe IMAP (plan du lot 8, §4.3, §15 ; décisions I4, I22). Écrit pour Lyxal
//! OS ; les valeurs de Stalwart (`receiver.rs`) sont citées en regard. Les autres limites de la
//! session (délais, connexions par compte, `APPENDLIMIT` de l'organisation, quota) appartiennent
//! à `lyxal_mail`.

/// Longueur minimale réglable d'une ligne de commande (hors littéraux).
pub const MIN_LINE_BYTES: usize = 8_192;
/// Longueur maximale réglable d'une ligne de commande (hors littéraux).
pub const MAX_LINE_BYTES: usize = 1 << 20;
/// Longueur par défaut d'une ligne de commande, `imap.max_line_bytes` (RFC 7162 §4 : accepter
/// de longues lignes ; Stalwart borne un argument à 8 000 octets).
pub const DEFAULT_LINE_BYTES: usize = 65_536;

/// Taille minimale réglable d'une commande entière, littéraux compris (hors message
/// d'`APPEND`).
pub const MIN_COMMAND_BYTES: usize = 65_536;
/// Taille maximale réglable d'une commande entière.
pub const MAX_COMMAND_BYTES: usize = 16 << 20;
/// Taille par défaut d'une commande entière, `imap.max_command_bytes` (Stalwart : 50 Mio).
pub const DEFAULT_COMMAND_BYTES: usize = 1 << 20;

/// Taille minimale réglable du message d'`APPEND`.
pub const MIN_APPEND_BYTES: u32 = 1 << 20;
/// Taille maximale réglable du message d'`APPEND` (1 Gio).
pub const MAX_APPEND_BYTES: u32 = 1 << 30;
/// Taille par défaut du message d'`APPEND`, `imap.max_append_bytes` (50 Mio, comme
/// `smtp.max_message_bytes`) ; la session la réduit à l'`APPENDLIMIT` de l'organisation.
pub const DEFAULT_APPEND_BYTES: u32 = 50 << 20;

/// Commande entière avant l'authentification (Stalwart : `MAX_UNAUTHENTICATED_REQUEST_SIZE`).
pub const UNAUTHENTICATED_COMMAND_BYTES: usize = 64 * 1024;
/// Littéral hors message d'`APPEND` (critères de recherche, noms).
pub const MAX_LITERAL_BYTES: u32 = 64 * 1024;
/// Littéral non synchronisé (`{n+}`, `LITERAL-`, RFC 7888 §4 ; décision I4).
pub const MAX_NON_SYNC_LITERAL_BYTES: u32 = 4_096;
/// Étiquette (Stalwart : `TAG_MAX_LEN`).
pub const MAX_TAG_BYTES: usize = 128;
/// Littéraux par commande.
pub const MAX_LITERALS_PER_COMMAND: usize = 1_000;
/// Profondeur de l'arbre des critères de `SEARCH` (contre l'épuisement de la pile).
pub const MAX_SEARCH_DEPTH: usize = 64;
/// Nœuds de l'arbre des critères de `SEARCH`.
pub const MAX_SEARCH_KEYS: usize = 1_000;
/// Intervalles d'un ensemble de séquences.
pub const MAX_SEQUENCE_RANGES: usize = 10_000;

/// Réglage hors bornes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LimitError {
    /// `max_line_bytes` hors de [`MIN_LINE_BYTES`] à [`MAX_LINE_BYTES`].
    #[error("imap.max_line_bytes hors des bornes 8 192 à 1 048 576")]
    LineBytes,
    /// `max_command_bytes` hors de [`MIN_COMMAND_BYTES`] à [`MAX_COMMAND_BYTES`].
    #[error("imap.max_command_bytes hors des bornes 65 536 à 16 Mio")]
    CommandBytes,
    /// `max_append_bytes` hors de [`MIN_APPEND_BYTES`] à [`MAX_APPEND_BYTES`].
    #[error("imap.max_append_bytes hors des bornes 1 Mio à 1 Gio")]
    AppendBytes,
}

/// Limites de lecture d'une session IMAP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImapLimits {
    max_line_bytes: usize,
    max_command_bytes: usize,
    max_append_bytes: u32,
}

impl ImapLimits {
    /// Limites contrôlées.
    pub fn new(
        max_line_bytes: usize,
        max_command_bytes: usize,
        max_append_bytes: u32,
    ) -> Result<Self, LimitError> {
        if !(MIN_LINE_BYTES..=MAX_LINE_BYTES).contains(&max_line_bytes) {
            return Err(LimitError::LineBytes);
        }
        if !(MIN_COMMAND_BYTES..=MAX_COMMAND_BYTES).contains(&max_command_bytes) {
            return Err(LimitError::CommandBytes);
        }
        if !(MIN_APPEND_BYTES..=MAX_APPEND_BYTES).contains(&max_append_bytes) {
            return Err(LimitError::AppendBytes);
        }
        Ok(Self {
            max_line_bytes,
            max_command_bytes,
            max_append_bytes,
        })
    }

    /// Longueur maximale d'une ligne de commande, littéraux exclus.
    pub const fn max_line_bytes(&self) -> usize {
        self.max_line_bytes
    }

    /// Taille maximale d'une commande entière, littéraux compris, message d'`APPEND` exclu.
    pub const fn max_command_bytes(&self) -> usize {
        self.max_command_bytes
    }

    /// Taille maximale du message d'`APPEND` admise par la syntaxe ; la session refuse avant
    /// lecture ce qui dépasse l'`APPENDLIMIT`, le quota ou le budget mémoire.
    pub const fn max_append_bytes(&self) -> u32 {
        self.max_append_bytes
    }
}

impl Default for ImapLimits {
    /// 64 Kio par ligne, 1 Mio par commande, 50 Mio par message d'`APPEND` (plan §15).
    fn default() -> Self {
        Self {
            max_line_bytes: DEFAULT_LINE_BYTES,
            max_command_bytes: DEFAULT_COMMAND_BYTES,
            max_append_bytes: DEFAULT_APPEND_BYTES,
        }
    }
}
