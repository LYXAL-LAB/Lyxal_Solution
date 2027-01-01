// SPDX-License-Identifier: AGPL-3.0-only

//! Accès aux fonctions SurrealQL publiques de `lyxal_mail` : un appel typé d'une ligne par
//! fonction (`LyxalSurrealCall::call_fn`). Les règles restent dans SurrealQL ; la session
//! SurrealDB du client détermine l'appelant (titulaire d'une boîte, administrateur, compte de
//! service, ou session système de l'hôte).

use async_trait::async_trait;
use lyxal_surreal::{LyxalSurrealCall, LyxalSurrealError, SurrealPool};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::models::{
    Account, AccountCreateParams, AccountCreated, AccountGetParams, AccountList, AccountListParams,
    AccountPurgeStep, AccountRefParams, AccountUpdateParams, ActiveBlocks, Address,
    AddressCreateParams, AddressList, AddressListParams, AddressRefParams, AddressUpdateParams,
    BlockActiveParams, BlockCreateParams, BlockDeleteParams, BlockListParams, BlockPage, Content,
    ContentAttachParams, ContentBeginParams, ContentExpired, ContentLocation, ContentReservation,
    CopyResult, Deleted, DeliveriesPurged, DeliveryBeginParams, DeliveryCommitParams,
    DeliveryCommitResult, DeliveryReservation, Domain, DomainCreateParams, DomainList,
    DomainListParams, DomainRefParams, DomainUpdateParams, ExpungeParams, ExpungeResult,
    FlagsSetParams, FlagsSetResult, JmapSieveActivateParams, JmapSieveActivated,
    JmapSieveCreateParams, JmapSieveDeleteParams, JmapSieveListParams, JmapSieveRows,
    JmapSieveUpdateParams, JmapSieveWritten, Mailbox, MailboxCreateParams, MailboxDeleteParams,
    MailboxDeleted, MailboxListParams, MailboxRefParams, MailboxScope, MailboxScopeParams,
    MailboxUpdateParams, MaintenanceParams, Message, MessageChanges, MessageChangesParams,
    MessageCreateParams, MessageListParams, MessagePage, MessageRefParams, MessageSizePage,
    MessageSortPage, MessageThreadPage, MoveResult, NetworkBlock, Quota, RecipientResolveParams,
    ResolvedRecipient, SettingsGetParams, SettingsSetParams, SettingsView, StateChange,
    StoredSettings, ThreadGetParams, Threads, TombstonesPurged, TransferParams, VacationGetParams,
    VacationPrepareParams, VacationPrepared, VacationRead, VacationSetParams,
};
use crate::models::{
    AccountResolution, AccountScope, AccountScopeParams, ChangeStates, ChangeStatesParams,
    EmailGetParams, EmailQueryChanges, EmailQueryChangesParams, EmailQueryPage, EmailQueryParams,
    EmailRows, JmapChanges, JmapChangesParams, JmapMailboxes, JmapMailboxesParams, JmapStates,
    MailboxChanges, SearchAccountResolveParams,
};
use crate::models::{
    DkimKey, DkimKeyActivateParams, DkimKeyCreateParams, DkimKeyListParams, DkimKeyPage,
    DkimPending, DkimPendingParams, DkimSigners, DkimSignersParams, DnsDeclareParams, DnsDeclared,
    DnsSyncParams, DnsSynced, DsnDoneParams, DsnMarked, DsnPending, DsnPendingParams, QueueClaim,
    QueueClaimParams, QueueCompleteParams, QueueCompleted, QueueFailParams, QueueFailed,
    QueuePrepareParams, QueuePrepared, QueuePurgeParams, QueuePurged, QueueReleaseParams,
    QueueReleased, QueueRenewParams, QueueRenewed, QueueStats, QueueStatsParams,
    ReturnRecordParams, ReturnRecorded, SenderCheck, SenderCheckParams, Submission,
    SubmissionBeginParams, SubmissionCancelParams, SubmissionCanceled, SubmissionCommitParams,
    SubmissionQueued, SubmissionRefParams, SubmissionReleased, SubmissionReservation,
};
use crate::models::{
    DmarcRowsParams, DmarcTallyFlushParams, EmittedRows, ReportCloseParams, ReportClosed,
    ReportDetail, ReportDue, ReportDueParams, ReportGetParams, ReportList, ReportListParams,
    ReportOpenParams, ReportOpened, ReportPurgeParams, ReportRowsAdded, ReportRowsReadParams,
    ReportSentParams, ReportSentResult, ReportSummary, ReportSummaryParams, ReportsPurged,
    TallyFlushParams, TallyFlushResult, TlsRowsParams,
};
use crate::models::{
    EmailCreateParams, EmailCreatedRow, EmailDestroyParams, EmailDestroyed, EmailUpdateParams,
    EmailUpdated, JmapMailboxCreateParams, JmapMailboxCreated, JmapMailboxDestroyParams,
    JmapMailboxDestroyed, JmapMailboxUpdateParams, JmapMailboxUpdated, UploadBeginParams,
    UploadCommitParams, UploadOpenParams, UploadReleaseParams, UploadReleased, UploadReservation,
    UploadRows, UploadStored, UploadsPurged,
};
use crate::models::{
    IdentityCreateParams, IdentityDeleteParams, IdentityListParams, IdentityRows,
    IdentityUpdateParams, IdentityWritten, JmapRecipientsPage, JmapRecipientsParams,
    JmapSubmissionDeleteParams, JmapSubmissionListParams, JmapSubmissionQuery, JmapSubmissions,
    SendingDestroyed,
};
use crate::models::{KeyResealList, KeyResealListParams, KeyResealParams, KeyResealed};
use crate::models::{
    MessageFlagsPage, MessageKeysParams, MessageSearchPage, MessageSearchParams, MessageUidPage,
    SubscriptionListParams, SubscriptionPage, SubscriptionSetParams, SubscriptionState,
};
use crate::models::{
    PushClaim, PushClaimParams, PushPurged, PushRecordParams, PushRecorded, PushRevokeParams,
    PushRevoked, PushSubscriptionCreateParams, PushSubscriptionCreated, PushSubscriptionListParams,
    PushSubscriptionRefParams, PushSubscriptionRows, PushSubscriptionUpdateParams,
    PushSubscriptionUpdated, PushSweepPage, PushSweepParams,
};
use crate::models::{
    QuarantineDeleteParams, QuarantineDeleted, QuarantineListParams, QuarantinePage,
    QuarantineReleaseParams, QuarantineReleased, QuarantineSummary, QuarantineSummaryParams,
};
use crate::models::{
    SearchFailedParams, SearchFailedResult, SearchIndexWriteParams, SearchIndexWritten,
    SearchKeyGetParams, SearchKeyRecord, SearchKeySetParams, SearchPending, SearchPendingParams,
    SearchReindexParams, SearchReindexResult, SearchTextResolveParams, SearchTexts,
};
use crate::models::{
    SieveActivateParams, SieveActivated, SieveBrokenMarked, SieveBrokenParams, SievePrepareParams,
    SievePrepared, SieveRedirectListParams, SieveRedirectPage, SieveRenameParams, SieveRenamed,
    SieveScript, SieveScriptDeleted, SieveScriptGetParams, SieveScriptListParams, SieveScriptPage,
    SieveScriptPutParams, SieveScriptRefParams, SieveScriptWritten, SieveSeenClaim,
    SieveSeenClaimParams, SieveSpace, SieveSpaceParams,
};
use crate::models::{
    SpamFeedbackParams, SpamFeedbackResult, SpamKeyOpened, SpamKeySetParams, SpamModelClaimParams,
    SpamModelCommitParams, SpamModelCommitted, SpamModelKey, SpamModelLease, SpamModelOpenParams,
    SpamModelOpened, SpamModelRefParams, SpamModelReset, SpamModelStatus, SpamPrepareParams,
    SpamPrepared, SpamRetrainDueParams, SpamRetrainPage, SpamSampleBatch, SpamSampleClaimParams,
    SpamSamplePage, SpamSamplePageParams, SpamSampleRecordParams, SpamSampleRecorded,
    SpamSenderAddParams, SpamSenderEntry, SpamSenderListParams, SpamSenderPage,
    SpamSenderRemoveParams, SpamSenderRemoved, SpamSentRecordParams, SpamSentRecorded,
    SpamTrainingBacklog, SpamTrainingBacklogParams, SpamTrapRecordParams, SpamTrapRecorded,
};
use crate::models::{
    StsDue, StsDueParams, StsPolicies, StsPolicyGetParams, StsPolicyStoreParams,
    StsPolicyStoreResult, StsServeParams, StsServed,
};

/// Store de `lyxal_mail` sur un client SurrealDB (`Surreal<Any>`), ou sur le pool de
/// connexions de la session système de l'hôte (`SurrealPool`) : chaque appel prend alors le
/// client du tour suivant. Une copie du store partage la session de l'original.
#[derive(Clone)]
pub struct MailStore {
    db: SurrealPool,
}

#[async_trait]
impl LyxalSurrealCall for MailStore {
    fn surreal_client(&self) -> &Surreal<Any> {
        self.db.client()
    }
}

type Call<T> = Result<T, LyxalSurrealError>;

/// Paramètres de `fn::mail_message_keys` dans la projection `fields` de leur wrapper.
fn keys_params(params: MessageKeysParams, fields: &str) -> MessageKeysParams {
    MessageKeysParams {
        fields: Some(fields.to_string()),
        ..params
    }
}

impl MailStore {
    /// Store sur un client déjà connecté (espace de noms et base choisis), ou sur un pool de
    /// clients de la même session.
    pub fn new(db: impl Into<SurrealPool>) -> Self {
        Self { db: db.into() }
    }

    /// `fn::mail_settings_get` : réglages d'une portée.
    pub async fn settings_get(&self, params: SettingsGetParams) -> Call<SettingsView> {
        self.call_fn("mail_settings_get", params).await
    }

    /// `fn::mail_settings_set` : réglages enregistrés.
    pub async fn settings_set(&self, params: SettingsSetParams) -> Call<StoredSettings> {
        self.call_fn("mail_settings_set", params).await
    }

    /// `fn::mail_domain_create` : domaine de courrier déclaré.
    pub async fn domain_create(&self, params: DomainCreateParams) -> Call<Domain> {
        self.call_fn("mail_domain_create", params).await
    }

    /// `fn::mail_domain_get` : domaine de courrier.
    pub async fn domain_get(&self, params: DomainRefParams) -> Call<Domain> {
        self.call_fn("mail_domain_get", params).await
    }

    /// `fn::mail_domain_list` : domaines d'une organisation.
    pub async fn domain_list(&self, params: DomainListParams) -> Call<DomainList> {
        self.call_fn("mail_domain_list", params).await
    }

    /// `fn::mail_domain_update` : domaine modifié.
    pub async fn domain_update(&self, params: DomainUpdateParams) -> Call<Domain> {
        self.call_fn("mail_domain_update", params).await
    }

    /// `fn::mail_domain_delete` : domaine vide supprimé.
    pub async fn domain_delete(&self, params: DomainRefParams) -> Call<Deleted> {
        self.call_fn("mail_domain_delete", params).await
    }

    /// `fn::mail_account_create` : compte, adresse principale et six dossiers.
    pub async fn account_create(&self, params: AccountCreateParams) -> Call<AccountCreated> {
        self.call_fn("mail_account_create", params).await
    }

    /// `fn::mail_account_get` : compte et quota effectif.
    pub async fn account_get(&self, params: AccountGetParams) -> Call<Account> {
        self.call_fn("mail_account_get", params).await
    }

    /// `fn::mail_account_list` : comptes d'une organisation.
    pub async fn account_list(&self, params: AccountListParams) -> Call<AccountList> {
        self.call_fn("mail_account_list", params).await
    }

    /// `fn::mail_account_update` : compte modifié.
    pub async fn account_update(&self, params: AccountUpdateParams) -> Call<Account> {
        self.call_fn("mail_account_update", params).await
    }

    /// `fn::mail_account_delete` : compte en suppression (purgé par la maintenance).
    pub async fn account_delete(&self, params: AccountRefParams) -> Call<Account> {
        self.call_fn("mail_account_delete", params).await
    }

    /// `fn::mail_quota_get` : quota d'un compte.
    pub async fn quota_get(&self, params: AccountGetParams) -> Call<Quota> {
        self.call_fn("mail_quota_get", params).await
    }

    /// `fn::mail_address_create` : adresse ou alias créé.
    pub async fn address_create(&self, params: AddressCreateParams) -> Call<Address> {
        self.call_fn("mail_address_create", params).await
    }

    /// `fn::mail_address_update` : adresse modifiée.
    pub async fn address_update(&self, params: AddressUpdateParams) -> Call<Address> {
        self.call_fn("mail_address_update", params).await
    }

    /// `fn::mail_address_delete` : adresse retirée.
    pub async fn address_delete(&self, params: AddressRefParams) -> Call<Deleted> {
        self.call_fn("mail_address_delete", params).await
    }

    /// `fn::mail_address_list` : adresses d'un domaine ou d'un compte.
    pub async fn address_list(&self, params: AddressListParams) -> Call<AddressList> {
        self.call_fn("mail_address_list", params).await
    }

    /// `fn::mail_recipient_resolve` : comptes qui reçoivent un destinataire (aucun relais).
    pub async fn recipient_resolve(
        &self,
        params: RecipientResolveParams,
    ) -> Call<ResolvedRecipient> {
        self.call_fn("mail_recipient_resolve", params).await
    }

    /// `fn::mail_delivery_begin` : remise ouverte (contenu réservé), ou message déjà remis.
    pub async fn delivery_begin(&self, params: DeliveryBeginParams) -> Call<DeliveryReservation> {
        self.call_fn("mail_delivery_begin", params).await
    }

    /// `fn::mail_delivery_commit` : lot de 1 à 32 messages inscrits dans un compte.
    pub async fn delivery_commit(
        &self,
        params: DeliveryCommitParams,
    ) -> Call<DeliveryCommitResult> {
        self.call_fn("mail_delivery_commit", params).await
    }

    /// `fn::mail_delivery_purge` : fiches d'idempotence et identifiants déjà vus des scripts
    /// Sieve échus retirés.
    pub async fn delivery_purge(&self, params: MaintenanceParams) -> Call<DeliveriesPurged> {
        self.call_fn("mail_delivery_purge", params).await
    }

    /// `fn::mail_sieve_script_list` : scripts Sieve d'un compte, sans leur texte.
    pub async fn sieve_script_list(&self, params: SieveScriptListParams) -> Call<SieveScriptPage> {
        self.call_fn("mail_sieve_script_list", params).await
    }

    /// `fn::mail_sieve_script_get` : script Sieve avec son texte.
    pub async fn sieve_script_get(&self, params: SieveScriptGetParams) -> Call<SieveScript> {
        self.call_fn("mail_sieve_script_get", params).await
    }

    /// `fn::mail_sieve_script_put` : script Sieve compilé écrit (créé ou texte remplacé).
    pub async fn sieve_script_put(&self, params: SieveScriptPutParams) -> Call<SieveScriptWritten> {
        self.call_fn("mail_sieve_script_put", params).await
    }

    /// `fn::mail_sieve_script_space` : place pour un script (`HAVESPACE`).
    pub async fn sieve_script_space(&self, params: SieveSpaceParams) -> Call<SieveSpace> {
        self.call_fn("mail_sieve_script_space", params).await
    }

    /// `fn::mail_sieve_script_activate` : script actif du compte remplacé, ou désactivé.
    pub async fn sieve_script_activate(&self, params: SieveActivateParams) -> Call<SieveActivated> {
        self.call_fn("mail_sieve_script_activate", params).await
    }

    /// `fn::mail_sieve_script_rename` : script Sieve renommé.
    pub async fn sieve_script_rename(&self, params: SieveRenameParams) -> Call<SieveRenamed> {
        self.call_fn("mail_sieve_script_rename", params).await
    }

    /// `fn::mail_sieve_script_delete` : script Sieve inactif supprimé.
    pub async fn sieve_script_delete(
        &self,
        params: SieveScriptRefParams,
    ) -> Call<SieveScriptDeleted> {
        self.call_fn("mail_sieve_script_delete", params).await
    }

    /// `fn::mail_sieve_prepare` : texte, adresses et dossiers pour exécuter le script actif d'un
    /// compte (remise).
    pub async fn sieve_prepare(&self, params: SievePrepareParams) -> Call<SievePrepared> {
        self.call_fn("mail_sieve_prepare", params).await
    }

    /// `fn::mail_vacation_prepare` : absence en cours d'un compte, avec ses adresses (remise).
    pub async fn vacation_prepare(&self, params: VacationPrepareParams) -> Call<VacationPrepared> {
        self.call_fn("mail_vacation_prepare", params).await
    }

    /// `fn::mail_sieve_seen_claim` : identifiant déjà vu d'un compte, ou réservé pour la remise
    /// (lecture et écriture dans une transaction ; un conflit est à rejouer par l'appelant).
    pub async fn sieve_seen_claim(&self, params: SieveSeenClaimParams) -> Call<SieveSeenClaim> {
        self.call_fn("mail_sieve_seen_claim", params).await
    }

    /// `fn::mail_sieve_script_broken` : script qui ne compile plus noté pour sa version.
    pub async fn sieve_script_broken(&self, params: SieveBrokenParams) -> Call<SieveBrokenMarked> {
        self.call_fn("mail_sieve_script_broken", params).await
    }

    /// `fn::mail_sieve_redirect_list` : comptes de l'organisation dont le script actif redirige.
    pub async fn sieve_redirect_list(
        &self,
        params: SieveRedirectListParams,
    ) -> Call<SieveRedirectPage> {
        self.call_fn("mail_sieve_redirect_list", params).await
    }

    /// `fn::mail_block_create` : réseau bloqué (entrée manuelle ou bannissement automatique).
    pub async fn block_create(&self, params: BlockCreateParams) -> Call<NetworkBlock> {
        self.call_fn("mail_block_create", params).await
    }

    /// `fn::mail_block_list` : liste de blocage, par curseur.
    pub async fn block_list(&self, params: BlockListParams) -> Call<BlockPage> {
        self.call_fn("mail_block_list", params).await
    }

    /// `fn::mail_block_delete` : réseau retiré de la liste de blocage.
    pub async fn block_delete(&self, params: BlockDeleteParams) -> Call<Deleted> {
        self.call_fn("mail_block_delete", params).await
    }

    /// `fn::mail_block_active` : réseaux bloqués en vigueur.
    pub async fn block_active(&self, params: BlockActiveParams) -> Call<ActiveBlocks> {
        self.call_fn("mail_block_active", params).await
    }

    /// `fn::mail_mailbox_create` : dossier créé (par nom, ou par chemin avec ses parents).
    pub async fn mailbox_create(&self, params: MailboxCreateParams) -> Call<Mailbox> {
        self.call_fn("mail_mailbox_create", params).await
    }

    /// `fn::mail_mailbox_get` : dossier et compteurs.
    pub async fn mailbox_get(&self, params: MailboxRefParams) -> Call<Mailbox> {
        self.call_fn("mail_mailbox_get", params).await
    }

    /// `fn::mail_mailbox_list` : dossiers d'un compte.
    pub async fn mailbox_list(&self, params: MailboxListParams) -> Call<Vec<Mailbox>> {
        self.call_fn("mail_mailbox_list", params).await
    }

    /// `fn::mail_mailbox_update` : dossier modifié (renommé, déplacé, abonnements suivis).
    pub async fn mailbox_update(&self, params: MailboxUpdateParams) -> Call<Mailbox> {
        self.call_fn("mail_mailbox_update", params).await
    }

    /// `fn::mail_mailbox_delete` : dossier supprimé.
    pub async fn mailbox_delete(&self, params: MailboxDeleteParams) -> Call<MailboxDeleted> {
        self.call_fn("mail_mailbox_delete", params).await
    }

    /// `fn::mail_message_create` : message inscrit.
    pub async fn message_create(&self, params: MessageCreateParams) -> Call<Message> {
        self.call_fn("mail_message_create", params).await
    }

    /// `fn::mail_message_get` : message.
    pub async fn message_get(&self, params: MessageRefParams) -> Call<Message> {
        self.call_fn("mail_message_get", params).await
    }

    /// `fn::mail_message_list` : page de messages d'un dossier (projections `summary`, `full`).
    pub async fn message_list(&self, params: MessageListParams) -> Call<MessagePage> {
        self.call_fn("mail_message_list", params).await
    }

    /// `fn::mail_message_list` en projection `uid` (`fields: "uid"`) : UID seuls.
    pub async fn message_list_uids(&self, params: MessageListParams) -> Call<MessageUidPage> {
        self.call_fn("mail_message_list", params).await
    }

    /// `fn::mail_message_list` en projection `flags` (`fields: "flags"`) : drapeaux et mots-clés.
    pub async fn message_list_flags(&self, params: MessageListParams) -> Call<MessageFlagsPage> {
        self.call_fn("mail_message_list", params).await
    }

    /// `fn::mail_message_keys` en projection `size` : UID et tailles (photographie de la boîte de
    /// POP3). Ces trois lectures se font sous la session système de l'hôte, avec les paramètres
    /// d'un dossier contrôlé ([`crate::MailboxGrant::keys`]).
    pub async fn message_keys_sizes(&self, params: MessageKeysParams) -> Call<MessageSizePage> {
        self.call_fn("mail_message_keys", keys_params(params, "size"))
            .await
    }

    /// `fn::mail_message_keys` en projection `sort` : clés de `SORT`.
    pub async fn message_keys_sort(&self, params: MessageKeysParams) -> Call<MessageSortPage> {
        self.call_fn("mail_message_keys", keys_params(params, "sort"))
            .await
    }

    /// `fn::mail_message_keys` en projection `thread` : clés de `THREAD`.
    pub async fn message_keys_thread(&self, params: MessageKeysParams) -> Call<MessageThreadPage> {
        self.call_fn("mail_message_keys", keys_params(params, "thread"))
            .await
    }

    /// `fn::mail_message_search` : UID d'une fenêtre du dossier qui satisfont les critères.
    pub async fn message_search(&self, params: MessageSearchParams) -> Call<MessageSearchPage> {
        self.call_fn("mail_message_search", params).await
    }

    /// `fn::mail_mailbox_scope` : contrôle du titulaire sur un dossier avant une lecture sous la
    /// session système (index plein texte, clés des messages ; au nom de l'utilisateur).
    pub async fn mailbox_scope(&self, params: MailboxScopeParams) -> Call<MailboxScope> {
        self.call_fn("mail_mailbox_scope", params).await
    }

    /// `fn::mail_search_text_resolve` : ensembles d'UID lus dans l'index (session système).
    pub async fn search_text_resolve(&self, params: SearchTextResolveParams) -> Call<SearchTexts> {
        self.call_fn("mail_search_text_resolve", params).await
    }

    /// `fn::mail_search_account_resolve` : messages d'un compte lus dans l'index (session système).
    pub async fn search_account_resolve(
        &self,
        params: SearchAccountResolveParams,
    ) -> Call<AccountResolution> {
        self.call_fn("mail_search_account_resolve", params).await
    }

    /// `fn::mail_key_reseal_list` : enveloppes scellées par une clé « fichiers » retirée.
    pub(crate) async fn key_reseal_list(&self, params: KeyResealListParams) -> Call<KeyResealList> {
        self.call_fn("mail_key_reseal_list", params).await
    }

    /// `fn::mail_key_reseal` : enveloppe rescellée rangée.
    pub(crate) async fn key_reseal(&self, params: KeyResealParams) -> Call<KeyResealed> {
        self.call_fn("mail_key_reseal", params).await
    }

    /// `fn::mail_search_key_get` : clé de recherche scellée d'un compte.
    pub async fn search_key_get(&self, params: SearchKeyGetParams) -> Call<SearchKeyRecord> {
        self.call_fn("mail_search_key_get", params).await
    }

    /// `fn::mail_search_key_set` : pose la clé de recherche scellée d'un compte (la première
    /// gagne).
    pub async fn search_key_set(&self, params: SearchKeySetParams) -> Call<SearchKeyRecord> {
        self.call_fn("mail_search_key_set", params).await
    }

    /// `fn::mail_search_index_write` : jetons de contenus écrits dans l'index.
    pub async fn search_index_write(
        &self,
        params: SearchIndexWriteParams,
    ) -> Call<SearchIndexWritten> {
        self.call_fn("mail_search_index_write", params).await
    }

    /// `fn::mail_search_pending` : contenus à indexer réservés sous bail.
    pub async fn search_pending(&self, params: SearchPendingParams) -> Call<SearchPending> {
        self.call_fn("mail_search_pending", params).await
    }

    /// `fn::mail_search_failed` : échecs d'indexation notés.
    pub async fn search_failed(&self, params: SearchFailedParams) -> Call<SearchFailedResult> {
        self.call_fn("mail_search_failed", params).await
    }

    /// `fn::mail_search_reindex` : contenus d'une version du découpage plus basse remis à
    /// indexer.
    pub async fn search_reindex(&self, params: SearchReindexParams) -> Call<SearchReindexResult> {
        self.call_fn("mail_search_reindex", params).await
    }

    /// `fn::mail_account_scope` : contrôle du titulaire sur un compte avant des lectures JMAP sous
    /// la session système (au nom de l'utilisateur).
    pub async fn account_scope(&self, params: AccountScopeParams) -> Call<AccountScope> {
        self.call_fn("mail_account_scope", params).await
    }

    /// `fn::mail_change_states` : états de comptes relus pour les notifications (session système).
    pub async fn change_states(&self, params: ChangeStatesParams) -> Call<ChangeStates> {
        self.call_fn("mail_change_states", params).await
    }

    /// `fn::mail_jmap_states` : états JMAP courants d'un compte.
    pub async fn jmap_states(&self, params: AccountScopeParams) -> Call<JmapStates> {
        self.call_fn("mail_jmap_states", params).await
    }

    /// `fn::mail_jmap_mailboxes` : dossiers d'un compte et leur état JMAP.
    pub async fn jmap_mailboxes(&self, params: JmapMailboxesParams) -> Call<JmapMailboxes> {
        self.call_fn("mail_jmap_mailboxes", params).await
    }

    /// `fn::mail_email_get` : messages d'un compte par identifiant JMAP.
    pub async fn email_get(&self, params: EmailGetParams) -> Call<EmailRows> {
        self.call_fn("mail_email_get", params).await
    }

    /// `fn::mail_email_changes` : messages changés depuis un état JMAP.
    pub async fn email_changes(&self, params: JmapChangesParams) -> Call<JmapChanges> {
        self.call_fn("mail_email_changes", params).await
    }

    /// `fn::mail_email_query` : fenêtre des messages d'un compte qui satisfont des critères.
    pub async fn email_query(&self, params: EmailQueryParams) -> Call<EmailQueryPage> {
        self.call_fn("mail_email_query", params).await
    }

    /// `fn::mail_email_query_changes` : résultats d'une requête changés depuis un état JMAP.
    pub async fn email_query_changes(
        &self,
        params: EmailQueryChangesParams,
    ) -> Call<EmailQueryChanges> {
        self.call_fn("mail_email_query_changes", params).await
    }

    /// `fn::mail_thread_changes` : fils changés depuis un état JMAP.
    pub async fn thread_changes(&self, params: JmapChangesParams) -> Call<JmapChanges> {
        self.call_fn("mail_thread_changes", params).await
    }

    /// `fn::mail_mailbox_changes` : dossiers changés depuis un état JMAP.
    pub async fn mailbox_changes(&self, params: JmapChangesParams) -> Call<MailboxChanges> {
        self.call_fn("mail_mailbox_changes", params).await
    }

    /// `fn::mail_message_changes` : changements depuis un numéro de modification.
    pub async fn message_changes(&self, params: MessageChangesParams) -> Call<MessageChanges> {
        self.call_fn("mail_message_changes", params).await
    }

    /// `fn::mail_message_flags_set` : drapeaux et mots-clés changés.
    pub async fn message_flags_set(&self, params: FlagsSetParams) -> Call<FlagsSetResult> {
        self.call_fn("mail_message_flags_set", params).await
    }

    /// `fn::mail_message_move` : messages déplacés.
    pub async fn message_move(&self, params: TransferParams) -> Call<MoveResult> {
        self.call_fn("mail_message_move", params).await
    }

    /// `fn::mail_message_copy` : messages copiés.
    pub async fn message_copy(&self, params: TransferParams) -> Call<CopyResult> {
        self.call_fn("mail_message_copy", params).await
    }

    /// `fn::mail_message_expunge` : messages effacés définitivement.
    pub async fn message_expunge(&self, params: ExpungeParams) -> Call<ExpungeResult> {
        self.call_fn("mail_message_expunge", params).await
    }

    /// `fn::mail_subscription_list` : abonnements IMAP d'un compte.
    pub async fn subscription_list(
        &self,
        params: SubscriptionListParams,
    ) -> Call<SubscriptionPage> {
        self.call_fn("mail_subscription_list", params).await
    }

    /// `fn::mail_subscription_set` : chemin abonné ou désabonné.
    pub async fn subscription_set(&self, params: SubscriptionSetParams) -> Call<SubscriptionState> {
        self.call_fn("mail_subscription_set", params).await
    }

    /// `fn::mail_thread_get` : messages visibles de fils, par date.
    pub async fn thread_get(&self, params: ThreadGetParams) -> Call<Threads> {
        self.call_fn("mail_thread_get", params).await
    }

    /// `fn::mail_content_begin` : contenu réservé avant l'écriture de son fichier.
    pub async fn content_begin(&self, params: ContentBeginParams) -> Call<ContentReservation> {
        self.call_fn("mail_content_begin", params).await
    }

    /// `fn::mail_content_attach` : contenu lié à son fichier écrit (session système).
    pub async fn content_attach(&self, params: ContentAttachParams) -> Call<Content> {
        self.call_fn("mail_content_attach", params).await
    }

    /// `fn::mail_content_open` : fichier à lire pour un message.
    pub async fn content_open(&self, params: MessageRefParams) -> Call<ContentLocation> {
        self.call_fn("mail_content_open", params).await
    }

    /// `fn::mail_content_expire` : contenus abandonnés et libérés retirés avec leur fichier.
    pub async fn content_expire(&self, params: MaintenanceParams) -> Call<ContentExpired> {
        self.call_fn("mail_content_expire", params).await
    }

    /// `fn::mail_tombstone_purge` : pierres tombales échues retirées.
    pub async fn tombstone_purge(&self, params: MaintenanceParams) -> Call<TombstonesPurged> {
        self.call_fn("mail_tombstone_purge", params).await
    }

    /// `fn::mail_account_purge_step` : une étape de la purge d'un compte en suppression.
    pub async fn account_purge_step(&self, params: MaintenanceParams) -> Call<AccountPurgeStep> {
        self.call_fn("mail_account_purge_step", params).await
    }

    /// `fn::mail_sender_check` : droit du compte de la session d'envoyer sous des adresses.
    pub async fn sender_check(&self, params: SenderCheckParams) -> Call<SenderCheck> {
        self.call_fn("mail_sender_check", params).await
    }

    /// `fn::mail_submission_begin` : dépôt ouvert dans la file d'envoi (fichier à écrire).
    pub async fn submission_begin(
        &self,
        params: SubmissionBeginParams,
    ) -> Call<SubmissionReservation> {
        self.call_fn("mail_submission_begin", params).await
    }

    /// `fn::mail_submission_commit` : fichier contrôlé, destinataires mis en file.
    pub async fn submission_commit(
        &self,
        params: SubmissionCommitParams,
    ) -> Call<SubmissionQueued> {
        self.call_fn("mail_submission_commit", params).await
    }

    /// `fn::mail_submission_abort` : dépôt non clos abandonné, compteurs rendus.
    pub async fn submission_abort(&self, params: SubmissionRefParams) -> Call<SubmissionReleased> {
        self.call_fn("mail_submission_abort", params).await
    }

    /// `fn::mail_submission_get` : envoi et ses destinataires.
    pub async fn submission_get(&self, params: SubmissionRefParams) -> Call<Submission> {
        self.call_fn("mail_submission_get", params).await
    }

    /// `fn::mail_submission_cancel` : destinataires en attente annulés.
    pub async fn submission_cancel(
        &self,
        params: SubmissionCancelParams,
    ) -> Call<SubmissionCanceled> {
        self.call_fn("mail_submission_cancel", params).await
    }

    /// `fn::mail_queue_claim` : destinataires réservés sous bail.
    pub async fn queue_claim(&self, params: QueueClaimParams) -> Call<QueueClaim> {
        self.call_fn("mail_queue_claim", params).await
    }

    /// `fn::mail_queue_renew` : baux renouvelés.
    pub async fn queue_renew(&self, params: QueueRenewParams) -> Call<QueueRenewed> {
        self.call_fn("mail_queue_renew", params).await
    }

    /// `fn::mail_queue_prepare` : envoi préparé (adresse de retour, préfixe).
    pub async fn queue_prepare(&self, params: QueuePrepareParams) -> Call<QueuePrepared> {
        self.call_fn("mail_queue_prepare", params).await
    }

    /// `fn::mail_queue_complete` : remises réussies écrites.
    pub async fn queue_complete(&self, params: QueueCompleteParams) -> Call<QueueCompleted> {
        self.call_fn("mail_queue_complete", params).await
    }

    /// `fn::mail_queue_fail` : échecs écrits, échéances suivantes.
    pub async fn queue_fail(&self, params: QueueFailParams) -> Call<QueueFailed> {
        self.call_fn("mail_queue_fail", params).await
    }

    /// `fn::mail_queue_release` : destinataires rendus sans essai compté.
    pub async fn queue_release(&self, params: QueueReleaseParams) -> Call<QueueReleased> {
        self.call_fn("mail_queue_release", params).await
    }

    /// `fn::mail_queue_dsn_done` : avis produits notés.
    pub async fn queue_dsn_done(&self, params: DsnDoneParams) -> Call<DsnMarked> {
        self.call_fn("mail_queue_dsn_done", params).await
    }

    /// `fn::mail_queue_dsn_pending` : avis finaux dus et non produits (reprise après une panne).
    pub async fn queue_dsn_pending(&self, params: DsnPendingParams) -> Call<DsnPending> {
        self.call_fn("mail_queue_dsn_pending", params).await
    }

    /// `fn::mail_queue_stats` : mesures de la file.
    pub async fn queue_stats(&self, params: QueueStatsParams) -> Call<QueueStats> {
        self.call_fn("mail_queue_stats", params).await
    }

    /// `fn::mail_queue_purge` : maintenance de la file.
    pub async fn queue_purge(&self, params: QueuePurgeParams) -> Call<QueuePurged> {
        self.call_fn("mail_queue_purge", params).await
    }

    /// `fn::mail_return_record` : avis reçu sur une adresse de retour.
    pub async fn return_record(&self, params: ReturnRecordParams) -> Call<ReturnRecorded> {
        self.call_fn("mail_return_record", params).await
    }

    /// `fn::mail_dkim_key_create` : fiche publique d'une clé DKIM.
    pub async fn dkim_key_create(&self, params: DkimKeyCreateParams) -> Call<DkimKey> {
        self.call_fn("mail_dkim_key_create", params).await
    }

    /// `fn::mail_dkim_key_activate` : clé DKIM active.
    pub async fn dkim_key_activate(&self, params: DkimKeyActivateParams) -> Call<DkimKey> {
        self.call_fn("mail_dkim_key_activate", params).await
    }

    /// `fn::mail_dkim_key_list` : enregistrements DKIM à publier.
    pub async fn dkim_key_list(&self, params: DkimKeyListParams) -> Call<DkimKeyPage> {
        self.call_fn("mail_dkim_key_list", params).await
    }

    /// `fn::mail_dkim_signers` : clés actives des domaines d'un message.
    pub async fn dkim_signers(&self, params: DkimSignersParams) -> Call<DkimSigners> {
        self.call_fn("mail_dkim_signers", params).await
    }

    /// `fn::mail_dkim_pending` : travail de la tâche de provisionnement.
    pub async fn dkim_pending(&self, params: DkimPendingParams) -> Call<DkimPending> {
        self.call_fn("mail_dkim_pending", params).await
    }

    /// `fn::mail_dns_declare` : enregistrements d'un domaine déclarés à `lyxal_infra`.
    pub async fn dns_declare(&self, params: DnsDeclareParams) -> Call<DnsDeclared> {
        self.call_fn("mail_dns_declare", params).await
    }

    /// `fn::mail_dns_sync` : domaines à déclarer, états relus, sujets disparus retirés.
    pub async fn dns_sync(&self, params: DnsSyncParams) -> Call<DnsSynced> {
        self.call_fn("mail_dns_sync", params).await
    }

    /// `fn::mail_report_open` : rapport reçu ouvert, déjà clos, ou limite du jour atteinte.
    pub async fn report_open(&self, params: ReportOpenParams) -> Call<ReportOpened> {
        self.call_fn("mail_report_open", params).await
    }

    /// `fn::mail_report_rows` : lot de lignes d'un rapport DMARC ouvert.
    pub async fn report_rows_dmarc(&self, params: DmarcRowsParams) -> Call<ReportRowsAdded> {
        self.call_fn("mail_report_rows", params).await
    }

    /// `fn::mail_report_rows` : lot de lignes d'un rapport TLS ouvert.
    pub async fn report_rows_tls(&self, params: TlsRowsParams) -> Call<ReportRowsAdded> {
        self.call_fn("mail_report_rows", params).await
    }

    /// `fn::mail_report_close` : rapport clos, sommes recalculées.
    pub async fn report_close(&self, params: ReportCloseParams) -> Call<ReportClosed> {
        self.call_fn("mail_report_close", params).await
    }

    /// `fn::mail_report_list` : rapports clos d'un domaine.
    pub async fn report_list(&self, params: ReportListParams) -> Call<ReportList> {
        self.call_fn("mail_report_list", params).await
    }

    /// `fn::mail_report_get` : rapport clos et ses lignes.
    pub async fn report_get(&self, params: ReportGetParams) -> Call<ReportDetail> {
        self.call_fn("mail_report_get", params).await
    }

    /// `fn::mail_report_summary` : résumé par jour et sources en échec.
    pub async fn report_summary(&self, params: ReportSummaryParams) -> Call<ReportSummary> {
        self.call_fn("mail_report_summary", params).await
    }

    /// `fn::mail_report_purge` : maintenance des rapports reçus et des comptes à émettre.
    pub async fn report_purge(&self, params: ReportPurgeParams) -> Call<ReportsPurged> {
        self.call_fn("mail_report_purge", params).await
    }

    /// `fn::mail_report_tally_flush` : ajoute un lot de comptes du registre du nœud.
    pub async fn report_tally_flush(&self, params: TallyFlushParams) -> Call<TallyFlushResult> {
        self.call_fn("mail_report_tally_flush", params).await
    }

    /// `fn::mail_report_tally_flush` : ajoute un lot de comptes DMARC du registre du nœud.
    pub async fn report_tally_flush_dmarc(
        &self,
        params: DmarcTallyFlushParams,
    ) -> Call<TallyFlushResult> {
        self.call_fn("mail_report_tally_flush", params).await
    }

    /// `fn::mail_report_due` : travaux d'envoi des rapports émis dus.
    pub async fn report_due(&self, params: ReportDueParams) -> Call<ReportDue> {
        self.call_fn("mail_report_due", params).await
    }

    /// `fn::mail_report_rows_read` : comptes d'un travail d'envoi, par pages.
    pub async fn report_rows_read(&self, params: ReportRowsReadParams) -> Call<EmittedRows> {
        self.call_fn("mail_report_rows_read", params).await
    }

    /// `fn::mail_report_sent` : clôt un essai d'envoi d'un rapport.
    pub async fn report_sent(&self, params: ReportSentParams) -> Call<ReportSentResult> {
        self.call_fn("mail_report_sent", params).await
    }

    /// `fn::mail_sts_policy_get` : politiques MTA-STS valides en cache.
    pub async fn sts_policy_get(&self, params: StsPolicyGetParams) -> Call<StsPolicies> {
        self.call_fn("mail_sts_policy_get", params).await
    }

    /// `fn::mail_sts_policy_store` : range une politique lue ou note un échec de lecture.
    pub async fn sts_policy_store(
        &self,
        params: StsPolicyStoreParams,
    ) -> Call<StsPolicyStoreResult> {
        self.call_fn("mail_sts_policy_store", params).await
    }

    /// `fn::mail_sts_due` : politiques à relire, expirées retirées.
    pub async fn sts_due(&self, params: StsDueParams) -> Call<StsDue> {
        self.call_fn("mail_sts_due", params).await
    }

    /// `fn::mail_sts_policy_serve` : politique d'un de nos domaines, servie par l'hôte.
    pub async fn sts_policy_serve(&self, params: StsServeParams) -> Call<StsServed> {
        self.call_fn("mail_sts_policy_serve", params).await
    }

    /// `fn::mail_spam_feedback` : retour du titulaire (sain ou indésirable) sur des messages.
    pub async fn spam_feedback(&self, params: SpamFeedbackParams) -> Call<SpamFeedbackResult> {
        self.call_fn("mail_spam_feedback", params).await
    }

    /// `fn::mail_spam_sender_list` : expéditeurs approuvés et bloqués d'un compte ou d'une
    /// organisation.
    pub async fn spam_sender_list(&self, params: SpamSenderListParams) -> Call<SpamSenderPage> {
        self.call_fn("mail_spam_sender_list", params).await
    }

    /// `fn::mail_spam_sender_add` : ajoute un expéditeur à une liste.
    pub async fn spam_sender_add(&self, params: SpamSenderAddParams) -> Call<SpamSenderEntry> {
        self.call_fn("mail_spam_sender_add", params).await
    }

    /// `fn::mail_spam_sender_remove` : retire une entrée d'une liste d'expéditeurs.
    pub async fn spam_sender_remove(
        &self,
        params: SpamSenderRemoveParams,
    ) -> Call<SpamSenderRemoved> {
        self.call_fn("mail_spam_sender_remove", params).await
    }

    /// `fn::mail_spam_model_status` : état du modèle anti-spam d'une organisation.
    pub async fn spam_model_status(&self, params: SpamModelRefParams) -> Call<SpamModelStatus> {
        self.call_fn("mail_spam_model_status", params).await
    }

    /// `fn::mail_spam_model_reset` : remise à zéro du modèle anti-spam d'une organisation.
    pub async fn spam_model_reset(&self, params: SpamModelRefParams) -> Call<SpamModelReset> {
        self.call_fn("mail_spam_model_reset", params).await
    }

    /// `fn::mail_spam_prepare` : données du verdict d'un message pour ses comptes destinataires.
    pub async fn spam_prepare(&self, params: SpamPrepareParams) -> Call<SpamPrepared> {
        self.call_fn("mail_spam_prepare", params).await
    }

    /// `fn::mail_quarantine_list` : messages retenus d'un compte, au titulaire.
    pub async fn quarantine_list(&self, params: QuarantineListParams) -> Call<QuarantinePage> {
        self.call_fn("mail_quarantine_list", params).await
    }

    /// `fn::mail_quarantine_release` : libère un message retenu dans la boîte de réception.
    pub async fn quarantine_release(
        &self,
        params: QuarantineReleaseParams,
    ) -> Call<QuarantineReleased> {
        self.call_fn("mail_quarantine_release", params).await
    }

    /// `fn::mail_quarantine_delete` : retire un message retenu sans le lire.
    pub async fn quarantine_delete(
        &self,
        params: QuarantineDeleteParams,
    ) -> Call<QuarantineDeleted> {
        self.call_fn("mail_quarantine_delete", params).await
    }

    /// `fn::mail_quarantine_summary` : nombre de messages retenus par compte, à l'administrateur.
    pub async fn quarantine_summary(
        &self,
        params: QuarantineSummaryParams,
    ) -> Call<QuarantineSummary> {
        self.call_fn("mail_quarantine_summary", params).await
    }

    /// `fn::mail_spam_sample_claim` : réserve des échantillons à apprendre.
    pub async fn spam_sample_claim(&self, params: SpamSampleClaimParams) -> Call<SpamSampleBatch> {
        self.call_fn("mail_spam_sample_claim", params).await
    }

    /// `fn::mail_spam_sample_record` : range les traits et la réputation d'échantillons réservés.
    pub async fn spam_sample_record(
        &self,
        params: SpamSampleRecordParams,
    ) -> Call<SpamSampleRecorded> {
        self.call_fn("mail_spam_sample_record", params).await
    }

    /// `fn::mail_spam_model_claim` : bail de l'entraîneur sur le modèle d'une organisation.
    pub async fn spam_model_claim(&self, params: SpamModelClaimParams) -> Call<SpamModelLease> {
        self.call_fn("mail_spam_model_claim", params).await
    }

    /// `fn::mail_spam_model_commit` : écrit une version du modèle sous le bail.
    pub async fn spam_model_commit(
        &self,
        params: SpamModelCommitParams,
    ) -> Call<SpamModelCommitted> {
        self.call_fn("mail_spam_model_commit", params).await
    }

    /// `fn::mail_spam_key_set` : pose la clé de hachage scellée d'un modèle.
    pub(crate) async fn spam_key_set(&self, params: SpamKeySetParams) -> Call<SpamModelKey> {
        self.call_fn("mail_spam_key_set", params).await
    }

    /// `fn::mail_spam_key_open` : clé de hachage scellée d'une organisation.
    pub(crate) async fn spam_key_open(&self, params: SpamModelOpenParams) -> Call<SpamKeyOpened> {
        self.call_fn("mail_spam_key_open", params).await
    }

    /// `fn::mail_spam_model_open` : modèle à charger par un nœud qui juge.
    pub(crate) async fn spam_model_open(
        &self,
        params: SpamModelOpenParams,
    ) -> Call<SpamModelOpened> {
        self.call_fn("mail_spam_model_open", params).await
    }

    /// `fn::mail_spam_sample_page` : échantillons gardés d'une organisation, par étiquette.
    pub async fn spam_sample_page(&self, params: SpamSamplePageParams) -> Call<SpamSamplePage> {
        self.call_fn("mail_spam_sample_page", params).await
    }

    /// `fn::mail_spam_retrain_due` : modèles à réentraîner ou à nettoyer.
    pub async fn spam_retrain_due(&self, params: SpamRetrainDueParams) -> Call<SpamRetrainPage> {
        self.call_fn("mail_spam_retrain_due", params).await
    }

    /// `fn::mail_spam_training_backlog` : retard de l'apprentissage.
    pub async fn spam_training_backlog(
        &self,
        params: SpamTrainingBacklogParams,
    ) -> Call<SpamTrainingBacklog> {
        self.call_fn("mail_spam_training_backlog", params).await
    }

    /// `fn::mail_spam_trap_record` : message reçu sur une adresse piège, appris « indésirable ».
    pub async fn spam_trap_record(&self, params: SpamTrapRecordParams) -> Call<SpamTrapRecorded> {
        self.call_fn("mail_spam_trap_record", params).await
    }

    /// `fn::mail_spam_sent_record` : destinataires écrits, comptés sains dans la réputation.
    pub async fn spam_sent_record(&self, params: SpamSentRecordParams) -> Call<SpamSentRecorded> {
        self.call_fn("mail_spam_sent_record", params).await
    }

    /// `fn::mail_upload_begin` : réserve la place d'un fichier téléversé.
    pub async fn upload_begin(&self, params: UploadBeginParams) -> Call<UploadReservation> {
        self.call_fn("mail_upload_begin", params).await
    }

    /// `fn::mail_upload_commit` : lie un téléversement à son fichier écrit.
    pub async fn upload_commit(&self, params: UploadCommitParams) -> Call<UploadStored> {
        self.call_fn("mail_upload_commit", params).await
    }

    /// `fn::mail_upload_release` : abandonne un téléversement qui n'a pas abouti.
    pub async fn upload_release(&self, params: UploadReleaseParams) -> Call<UploadReleased> {
        self.call_fn("mail_upload_release", params).await
    }

    /// `fn::mail_upload_open` : fichiers téléversés à lire.
    pub async fn upload_open(&self, params: UploadOpenParams) -> Call<UploadRows> {
        self.call_fn("mail_upload_open", params).await
    }

    /// `fn::mail_upload_purge` : fichiers téléversés échus retirés.
    pub async fn upload_purge(&self, params: MaintenanceParams) -> Call<UploadsPurged> {
        self.call_fn("mail_upload_purge", params).await
    }

    /// `fn::mail_push_subscription_list` : abonnements aux notifications d'une connexion.
    pub async fn push_subscription_list(
        &self,
        params: PushSubscriptionListParams,
    ) -> Call<PushSubscriptionRows> {
        self.call_fn("mail_push_subscription_list", params).await
    }

    /// `fn::mail_push_subscription_create` : range un abonnement.
    pub async fn push_subscription_create(
        &self,
        params: PushSubscriptionCreateParams,
    ) -> Call<PushSubscriptionCreated> {
        self.call_fn("mail_push_subscription_create", params).await
    }

    /// `fn::mail_push_subscription_update` : preuve, expiration et types.
    pub async fn push_subscription_update(
        &self,
        params: PushSubscriptionUpdateParams,
    ) -> Call<PushSubscriptionUpdated> {
        self.call_fn("mail_push_subscription_update", params.into_params())
            .await
    }

    /// `fn::mail_push_subscription_delete` : détruit un abonnement.
    pub async fn push_subscription_delete(
        &self,
        params: PushSubscriptionRefParams,
    ) -> Call<Deleted> {
        self.call_fn("mail_push_subscription_delete", params).await
    }

    /// `fn::mail_push_sweep` : page d'abonnements et envois à faire.
    pub async fn push_sweep(&self, params: PushSweepParams) -> Call<PushSweepPage> {
        self.call_fn("mail_push_sweep", params).await
    }

    /// `fn::mail_push_claim` : réserve des envois.
    pub async fn push_claim(&self, params: PushClaimParams) -> Call<PushClaim> {
        self.call_fn("mail_push_claim", params).await
    }

    /// `fn::mail_push_record` : issue d'un envoi réservé.
    pub async fn push_record(&self, params: PushRecordParams) -> Call<PushRecorded> {
        self.call_fn("mail_push_record", params).await
    }

    /// `fn::mail_push_revoke` : abonnements d'un mot de passe d'application révoqué.
    pub async fn push_revoke(&self, params: PushRevokeParams) -> Call<PushRevoked> {
        self.call_fn("mail_push_revoke", params).await
    }

    /// `fn::mail_push_purge` : abonnements finis retirés.
    pub async fn push_purge(&self, params: MaintenanceParams) -> Call<PushPurged> {
        self.call_fn("mail_push_purge", params).await
    }

    /// `fn::mail_email_create` : inscrit un message dans un compte.
    pub async fn email_create(&self, params: EmailCreateParams) -> Call<EmailCreatedRow> {
        self.call_fn("mail_email_create", params).await
    }

    /// `fn::mail_email_update` : même changement sur des messages, tout ou rien.
    pub async fn email_update(&self, params: EmailUpdateParams) -> Call<EmailUpdated> {
        self.call_fn("mail_email_update", params).await
    }

    /// `fn::mail_email_destroy` : efface des messages.
    pub async fn email_destroy(&self, params: EmailDestroyParams) -> Call<EmailDestroyed> {
        self.call_fn("mail_email_destroy", params).await
    }

    /// `fn::mail_jmap_mailbox_create` : crée un dossier.
    pub async fn jmap_mailbox_create(
        &self,
        params: JmapMailboxCreateParams,
    ) -> Call<JmapMailboxCreated> {
        self.call_fn("mail_jmap_mailbox_create", params).await
    }

    /// `fn::mail_jmap_mailbox_update` : modifie des dossiers, tout ou rien.
    pub async fn jmap_mailbox_update(
        &self,
        params: JmapMailboxUpdateParams,
    ) -> Call<JmapMailboxUpdated> {
        self.call_fn("mail_jmap_mailbox_update", params).await
    }

    /// `fn::mail_jmap_mailbox_destroy` : supprime un dossier.
    pub async fn jmap_mailbox_destroy(
        &self,
        params: JmapMailboxDestroyParams,
    ) -> Call<JmapMailboxDestroyed> {
        self.call_fn("mail_jmap_mailbox_destroy", params).await
    }

    /// `fn::mail_vacation_get` : réponse d'absence d'un compte.
    pub async fn vacation_get(&self, params: VacationGetParams) -> Call<VacationRead> {
        self.call_fn("mail_vacation_get", params).await
    }

    /// `fn::mail_vacation_set` : écrit la réponse d'absence entière d'un compte.
    pub async fn vacation_set(&self, params: VacationSetParams) -> Call<StateChange> {
        self.call_fn("mail_vacation_set", params).await
    }

    /// `fn::mail_jmap_sieve_list` : scripts d'un compte, sans leur texte.
    pub async fn jmap_sieve_list(&self, params: JmapSieveListParams) -> Call<JmapSieveRows> {
        self.call_fn("mail_jmap_sieve_list", params).await
    }

    /// `fn::mail_jmap_sieve_create` : crée un script inactif.
    pub async fn jmap_sieve_create(&self, params: JmapSieveCreateParams) -> Call<JmapSieveWritten> {
        self.call_fn("mail_jmap_sieve_create", params).await
    }

    /// `fn::mail_jmap_sieve_update` : change le nom ou le texte d'un script.
    pub async fn jmap_sieve_update(&self, params: JmapSieveUpdateParams) -> Call<JmapSieveWritten> {
        self.call_fn("mail_jmap_sieve_update", params).await
    }

    /// `fn::mail_jmap_sieve_delete` : supprime un script inactif.
    pub async fn jmap_sieve_delete(&self, params: JmapSieveDeleteParams) -> Call<StateChange> {
        self.call_fn("mail_jmap_sieve_delete", params).await
    }

    /// `fn::mail_jmap_sieve_activate` : arrête le script actif, puis en active un.
    pub async fn jmap_sieve_activate(
        &self,
        params: JmapSieveActivateParams,
    ) -> Call<JmapSieveActivated> {
        self.call_fn("mail_jmap_sieve_activate", params).await
    }

    /// `fn::mail_identity_list` : identités d'envoi d'un compte.
    pub async fn identity_list(&self, params: IdentityListParams) -> Call<IdentityRows> {
        self.call_fn("mail_identity_list", params).await
    }

    /// `fn::mail_identity_changes` : identités changées depuis un état.
    pub async fn identity_changes(&self, params: JmapChangesParams) -> Call<JmapChanges> {
        self.call_fn("mail_identity_changes", params).await
    }

    /// `fn::mail_identity_create` : crée une identité.
    pub async fn identity_create(&self, params: IdentityCreateParams) -> Call<IdentityWritten> {
        self.call_fn("mail_identity_create", params).await
    }

    /// `fn::mail_identity_update` : modifie une identité.
    pub async fn identity_update(&self, params: IdentityUpdateParams) -> Call<IdentityWritten> {
        self.call_fn("mail_identity_update", params).await
    }

    /// `fn::mail_identity_delete` : détruit une identité.
    pub async fn identity_delete(&self, params: IdentityDeleteParams) -> Call<SendingDestroyed> {
        self.call_fn("mail_identity_delete", params).await
    }

    /// `fn::mail_jmap_submission_list` : envois JMAP d'un compte, sans leurs destinataires.
    pub async fn jmap_submissions(
        &self,
        params: JmapSubmissionListParams,
    ) -> Call<JmapSubmissions> {
        self.call_fn("mail_jmap_submission_list", params).await
    }

    /// `fn::mail_jmap_submission_recipients` : destinataires d'envois JMAP.
    pub async fn jmap_submission_recipients(
        &self,
        params: JmapRecipientsParams,
    ) -> Call<JmapRecipientsPage> {
        self.call_fn("mail_jmap_submission_recipients", params)
            .await
    }

    /// `fn::mail_jmap_submission_changes` : envois changés depuis un état.
    pub async fn jmap_submission_changes(&self, params: JmapChangesParams) -> Call<JmapChanges> {
        self.call_fn("mail_jmap_submission_changes", params).await
    }

    /// `fn::mail_jmap_submission_query` : critères et clés de tri des envois d'un compte.
    pub async fn jmap_submission_query(
        &self,
        params: AccountScopeParams,
    ) -> Call<JmapSubmissionQuery> {
        self.call_fn("mail_jmap_submission_query", params).await
    }

    /// `fn::mail_jmap_submission_delete` : retire un envoi de l'historique.
    pub async fn jmap_submission_delete(
        &self,
        params: JmapSubmissionDeleteParams,
    ) -> Call<SendingDestroyed> {
        self.call_fn("mail_jmap_submission_delete", params).await
    }
}
