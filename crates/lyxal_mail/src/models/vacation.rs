// SPDX-License-Identifier: AGPL-3.0-only

//! Réponse d'absence d'un compte (`fn::mail_vacation_*`, sous-lot 12g).

use lyxal_surreal::SurrealValue;

use super::sieve::SieveMailbox;
use super::types::MailDatetime;

/// Paramètres de `fn::mail_vacation_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct VacationGetParams {
    /// Compte (`mail_account:<clé>`) ; absent : celui de la session.
    pub account: Option<String>,
}

/// Réponse d'absence réglée par la personne.
#[derive(Clone, Default, PartialEq, Eq, SurrealValue)]
pub struct Vacation {
    /// En service.
    pub enabled: bool,
    /// Début, inclus.
    pub from_date: Option<MailDatetime>,
    /// Fin, exclue.
    pub to_date: Option<MailDatetime>,
    /// Sujet.
    pub subject: Option<String>,
    /// Texte.
    pub text_body: Option<String>,
    /// Texte en HTML.
    pub html_body: Option<String>,
}

/// Les textes sont personnels : seulement l'état et les dates.
impl std::fmt::Debug for Vacation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vacation")
            .field("enabled", &self.enabled)
            .field("from_date", &self.from_date)
            .field("to_date", &self.to_date)
            .finish_non_exhaustive()
    }
}

/// Résultat de `fn::mail_vacation_get`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct VacationRead {
    /// Réponse d'absence (hors service et vide si rien n'a été réglé).
    pub vacation: Vacation,
    /// État JMAP.
    pub state: i64,
}

/// Paramètres de `fn::mail_vacation_set` : la réponse d'absence entière.
#[derive(Clone, SurrealValue)]
pub struct VacationSetParams {
    /// Compte.
    pub account: String,
    /// État attendu (`ifInState`).
    pub if_state: Option<i64>,
    /// En service.
    pub enabled: bool,
    /// Début, inclus.
    pub from_date: Option<MailDatetime>,
    /// Fin, exclue.
    pub to_date: Option<MailDatetime>,
    /// Sujet (255 caractères, une ligne).
    pub subject: Option<String>,
    /// Texte (32 Kio).
    pub text_body: Option<String>,
    /// Texte en HTML (64 Kio).
    pub html_body: Option<String>,
}

/// Paramètres de `fn::mail_vacation_prepare` (remise, session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct VacationPrepareParams {
    /// Compte destinataire.
    pub account: String,
}

/// Textes d'une absence en cours.
#[derive(Clone, PartialEq, Eq, SurrealValue)]
pub struct VacationReply {
    /// Numéro de l'absence.
    pub episode: i64,
    /// Sujet.
    pub subject: Option<String>,
    /// Texte.
    pub text_body: Option<String>,
    /// Texte en HTML.
    pub html_body: Option<String>,
}

/// Résultat de `fn::mail_vacation_prepare`.
#[derive(Clone, PartialEq, Eq, SurrealValue)]
pub struct VacationPrepared {
    /// Absence en cours ; absente : hors service ou hors de ses dates.
    pub vacation: Option<VacationReply>,
    /// Adresse principale, autres adresses, puis alias actifs du compte.
    pub addresses: Vec<String>,
    /// Séparateur de sous-adresse.
    pub separator: Option<String>,
    /// Dossiers « Junk » et « Corbeille » : un message rangé là ne reçoit pas de réponse.
    pub quiet: Vec<SieveMailbox>,
}

/// États avant et après une écriture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct StateChange {
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après l'écriture.
    pub new_state: i64,
}
