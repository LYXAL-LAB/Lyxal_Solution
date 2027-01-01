// SPDX-License-Identifier: AGPL-3.0-only

//! Changements des comptes, pour les connexions qui les attendent : veille d'IMAP (plan du lot 8,
//! §12 ; décision I9) et notifications de JMAP (sous-lot 12h).
//!
//! Toute écriture d'un message ou d'un dossier fait avancer le numéro de modification de son
//! compte dans la même transaction. Le nœud tient **deux** requêtes `LIVE` sur la connexion fixe
//! de sa session système ([`ChangesWorker`], `LyxalWorker` supervisé), une par table
//! ([`Feed`]), quel que soit le nombre de connexions :
//!
//! * elles ne portent que des numéros et des compteurs : **aucune donnée de la boîte** ;
//! * le hub en mémoire ([`ChangeHub`]) réveille les seules connexions du compte. Il garde pour
//!   chacune la dernière valeur, jamais une file ;
//! * une session IMAP réveillée relit ses changements **sous sa propre session**. Une connexion
//!   JMAP envoie les numéros reçus ([`AccountState`]) ;
//! * une requête coupée (erreur, fin du flux, requête supprimée par la base : contrôle
//!   `INFO FOR TABLE` toutes les minutes) est rouverte, chacune à part.
//!
//! **Sans requête active**, les sessions IMAP relisent leur dossier toutes les 30 s. Pour JMAP,
//! c'est le worker qui relit les états des comptes suivis (`fn::mail_change_states`, par lots de
//! 500), toutes les 30 s et après chaque réouverture, et qui contrôle au même rythme les droits de
//! leurs sessions (`fn::auth_app_password_permitted`, mêmes lots). La sonde du module passe à
//! « dégradé » après une minute sans requête.

mod hub;
mod worker;

pub use hub::{
    AccountState, ChangeHub, ChangeHubSettings, ChangeSubscription, Feed, StateSubscription,
};
pub(crate) use hub::{Rights, RightsSubscription};
pub use worker::ChangesWorker;
