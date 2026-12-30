// SPDX-License-Identifier: AGPL-3.0-only

//! Mise en file d'un message déposé (plan du lot 6, §8.5, étape 6) : trois allers-retours.
//!
//! 1. `fn::mail_submission_begin` **au nom de l'utilisateur** (droit d'expéditeur, destinataires,
//!    taille, limites d'envoi prises) : envoi `pending` et clé du fichier ;
//! 2. écriture chiffrée du fichier par `lyxal_storage` sous la session système de l'hôte, dans le
//!    bucket `lyxal-mail` de l'organisation (créé s'il manque) ;
//! 3. `fn::mail_submission_commit` sous la session système : fichier contrôlé, destinataires en
//!    file, en une transaction.
//!
//! Transfert ou avis (clé d'idempotence) déjà mis en file : `begin` le rend, rien n'est écrit.
//!
//! Atomicité : une écriture du fichier en échec fait abandonner l'envoi
//! (`fn::mail_submission_abort` au nom de l'utilisateur, compteurs rendus) ; une clôture refusée
//! par la base fait supprimer le fichier, que rien ne référence, et abandonner l'envoi ; après une
//! panne dont on ne sait pas si la clôture a eu lieu, l'envoi est relu : en file, il est rendu
//! comme tel ; encore ouvert, il est abandonné ; illisible, rien n'est supprimé et un envoi resté
//! `pending` est retiré avec son fichier par la maintenance (`fn::mail_queue_purge`).

use bytes::Bytes;
use lyxal_surreal::ToSql;

use crate::error::{MailError, MailResult};
use crate::ingest::{MailIngest, CONFLICT_REPLAY};
use crate::models::{
    SubmissionBeginParams, SubmissionCommitParams, SubmissionQueued, SubmissionRefParams,
};
use crate::store::MailStore;

/// Message qui n'a pas été mis en file.
pub(crate) struct QueueFailure {
    pub(crate) error: MailError,
    /// La mise en file a peut-être eu lieu : l'appelant ne doit pas dire que rien n'est parti.
    pub(crate) unknown: bool,
}

impl From<MailError> for QueueFailure {
    fn from(error: MailError) -> Self {
        Self {
            error,
            unknown: false,
        }
    }
}

impl MailIngest {
    /// Inscrit un message déposé dans la file d'envoi : `begin` sous la session de l'appelant
    /// (`caller`), fichier et clôture sous la session système de l'hôte. `params.size` doit être
    /// la taille de `raw`.
    pub async fn queue_submission(
        &self,
        caller: &MailStore,
        params: SubmissionBeginParams,
        raw: Bytes,
    ) -> MailResult<SubmissionQueued> {
        self.enqueue(caller, params, raw, None)
            .await
            .map_err(|failure| failure.error)
    }

    /// Comme [`Self::queue_submission`], et dit si l'envoi a pu partir malgré l'échec ;
    /// `if_state` : état (`EmailSubmission`) exigé d'un dépôt JMAP.
    pub(crate) async fn enqueue(
        &self,
        caller: &MailStore,
        params: SubmissionBeginParams,
        raw: Bytes,
        if_state: Option<i64>,
    ) -> Result<SubmissionQueued, QueueFailure> {
        if !self.is_available() {
            return Err(MailError::Unavailable(
                "stockage chiffré indisponible (support ou clé maîtresse)".to_string(),
            )
            .into());
        }
        let size = raw.len() as u64;
        let reserved = CONFLICT_REPLAY
            .run(|| caller.submission_begin(params.clone()))
            .await
            .map_err(MailError::from)?;
        // Transfert ou avis déjà mis en file (nouvel essai, reprise) : aucun second envoi
        if let Some(queued) = reserved.queued {
            return Ok(queued);
        }
        let submission = reserved.submission.to_sql();
        let object = match self
            .write_file(
                &reserved.tenant,
                &reserved.bucket_name,
                &reserved.key,
                raw,
                size,
            )
            .await
        {
            Ok(object) => object,
            Err(error) => {
                self.release(caller, &submission).await;
                return Err(error.into());
            }
        };
        let commit = SubmissionCommitParams {
            submission: submission.clone(),
            object: object.clone(),
            if_state,
        };
        match CONFLICT_REPLAY
            .run(|| self.system().submission_commit(commit.clone()))
            .await
        {
            Ok(queued) => Ok(queued),
            Err(error) => {
                let conflict = error.is_transient_conflict();
                let error = MailError::from(error);
                if !error.is_business() && !conflict {
                    return self.settle(caller, &submission, error).await;
                }
                let error = self.abandon(&object, error).await;
                self.release(caller, &submission).await;
                Err(error.into())
            }
        }
    }

    /// Clôture dont l'issue est inconnue (panne) : l'envoi, dont l'identifiant est connu, est relu.
    /// En file, il est rendu, sans états ; encore ouvert, il est abandonné ; illisible, personne ne
    /// sait s'il partira.
    async fn settle(
        &self,
        caller: &MailStore,
        submission: &str,
        error: MailError,
    ) -> Result<SubmissionQueued, QueueFailure> {
        let params = SubmissionRefParams {
            submission: submission.to_string(),
        };
        let unknown = |error| QueueFailure {
            error,
            unknown: true,
        };
        let Ok(read) = self.system().submission_get(params.clone()).await else {
            return Err(unknown(error));
        };
        if let Some(queued_at) = read.queued_at {
            return Ok(SubmissionQueued {
                submission: read.id,
                recipients: read.recipient_count,
                queued_at,
                old_state: None,
                new_state: None,
            });
        }
        // L'abandon et une clôture encore en cours écrivent la même fiche : une seule passe
        match caller.submission_abort(params).await {
            Ok(_) => Err(error.into()),
            Err(_) => Err(unknown(error)),
        }
    }

    /// Abandon d'un envoi non clos (compteurs rendus) ; un échec est journalisé, l'envoi est
    /// retiré par la maintenance à la fin de son délai.
    async fn release(&self, caller: &MailStore, submission: &str) {
        let params = SubmissionRefParams {
            submission: submission.to_string(),
        };
        if let Err(error) = caller.submission_abort(params).await {
            tracing::warn!(code = %MailError::from(error).code(), "dépôt non abandonné : retiré par la maintenance");
        }
    }
}
