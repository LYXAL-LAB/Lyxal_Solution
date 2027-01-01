// SPDX-License-Identifier: AGPL-3.0-only

//! Contrats publics des fonctions SurrealQL `fn::mail_*` : paramètres (`XxxParams`) et
//! résultats. Les identifiants transmis sont des textes `table:clé` (règle `record` de
//! `lyxal_core`) ; un champ absent prend la valeur par défaut de la fonction.

mod account;
mod block;
mod content;
mod dkim;
mod dns;
mod domain;
mod key;
mod mailbox;
mod message;
mod push;
mod quarantine;
mod queue;
mod reception;
mod report;
mod search;
mod sending;
mod settings;
mod sieve;
mod spam;
mod sts;
mod submission;
mod subscription;
mod sync;
mod types;
mod upload;
mod vacation;
mod write;

pub use account::{
    Account, AccountCreateParams, AccountCreated, AccountGetParams, AccountList, AccountListParams,
    AccountRefParams, AccountUpdateParams, Address, AddressCreateParams, AddressList,
    AddressListParams, AddressRefParams, AddressUpdateParams, Quota, QuotaResource,
};
pub use block::{
    ActiveBlocks, BlockActiveParams, BlockCreateParams, BlockDeleteParams, BlockListParams,
    BlockPage, BlockReason, NetworkBlock,
};
pub use content::{
    AccountPurgeStep, Content, ContentAttachParams, ContentBeginParams, ContentExpired,
    ContentLocation, ContentReservation, MaintenanceParams, TombstonesPurged,
};
pub use dkim::{
    DkimAlgorithm, DkimKey, DkimKeyActivateParams, DkimKeyCreateParams, DkimKeyListParams,
    DkimKeyPage, DkimKeyState, DkimMissing, DkimPending, DkimPendingKey, DkimPendingParams,
    DkimRecord, DkimSignerKey, DkimSigners, DkimSignersParams,
};
pub use dns::{
    DnsDavConfig, DnsDeclareParams, DnsDeclared, DnsJmapConfig, DnsMtaStsConfig, DnsMxHost,
    DnsPublishConfig, DnsRecordState, DnsSyncParams, DnsSynced, DomainDns, DomainDnsState,
};
pub use domain::{
    Deleted, Domain, DomainCreateParams, DomainList, DomainListParams, DomainMtaSts,
    DomainRefParams, DomainUpdateParams,
};
pub(crate) use key::{KeyResealList, KeyResealListParams, KeyResealParams, KeyResealed};
pub use mailbox::{
    Mailbox, MailboxCreateParams, MailboxDeleteParams, MailboxDeleted, MailboxListParams,
    MailboxRefParams, MailboxScope, MailboxScopeParams, MailboxUpdateParams,
};
pub use message::{
    ChangedMessage, CopiedMessage, CopyResult, EnvelopeAddress, ExpungeParams, ExpungeResult,
    FlagsSetParams, FlagsSetResult, Message, MessageChanges, MessageChangesParams,
    MessageCreateParams, MessageCursor, MessageEnvelope, MessageFlagsPage, MessageFlagsRow,
    MessageKeysParams, MessageListParams, MessagePage, MessagePageNext, MessageRefParams,
    MessageSearchPage, MessageSearchParams, MessageSizePage, MessageSizeRow, MessageSortPage,
    MessageSortRow, MessageTarget, MessageThreadPage, MessageThreadRow, MessageUidPage,
    MessageVersion, MoveResult, MovedMessage, RemovedEntry, SearchHeader, SearchNode,
    SortKeyFields, SystemFlag, Thread, ThreadGetParams, Threads, TransferParams, UidRange,
};
pub use push::{
    ClaimedPush, LaterPush, PushClaim, PushClaimParams, PushNumbers, PushPurged, PushRecordParams,
    PushRecorded, PushRevokeParams, PushRevoked, PushSubscriptionCreateParams,
    PushSubscriptionCreated, PushSubscriptionListParams, PushSubscriptionRefParams,
    PushSubscriptionRow, PushSubscriptionRows, PushSubscriptionUpdateParams,
    PushSubscriptionUpdated, PushSweepPage, PushSweepParams,
};
pub use quarantine::{
    QuarantineCount, QuarantineDeleteParams, QuarantineDeleted, QuarantineEnvelope, QuarantineItem,
    QuarantineListParams, QuarantinePage, QuarantineReason, QuarantineReleaseParams,
    QuarantineReleased, QuarantineSummary, QuarantineSummaryParams,
};
pub use queue::{
    ClaimedRecipient, DeliveredItem, DestinationFailure, DsnAction, DsnDoneParams, DsnDue,
    DsnMarked, DsnPending, DsnPendingDue, DsnPendingParams, FailedItem, FailedOutcome, QueueClaim,
    QueueClaimParams, QueueCompleteParams, QueueCompleted, QueueFailParams, QueueFailed,
    QueueOutcome, QueuePrepareParams, QueuePrepared, QueuePurgeParams, QueuePurged,
    QueueReleaseParams, QueueReleased, QueueRenewParams, QueueRenewed, QueueStats,
    QueueStatsParams, QueuedContent, ReturnAction, ReturnItem, ReturnRecordParams, ReturnRecorded,
};
pub use reception::{
    ActiveSieve, DeliveriesPurged, DeliveryBeginParams, DeliveryCommitParams, DeliveryCommitResult,
    DeliveryItem, DeliveryItemError, DeliveryItemMessage, DeliveryItemResult, DeliveryLearn,
    DeliveryLearnSource, DeliveryReservation, DeliverySieve, DeliveryTarget, Reception,
    RecipientAccount, RecipientKind, RecipientResolveParams, ReportKind, ResolvedRecipient,
    SieveSeen, SpamResult, SpamVerdictKind, SpecialUse,
};
pub use report::{
    DmarcDkimAuth, DmarcPublished, DmarcReportRow, DmarcRowAuth, DmarcRowsParams, DmarcSpfAuth,
    DmarcTallyAuth, DmarcTallyDkim, DmarcTallyFlushParams, DmarcTallyItem, DmarcTallyKey,
    DmarcTallySpf, EmittedRow, EmittedRows, FailingSource, ReportCloseParams, ReportClosed,
    ReportDay, ReportDetail, ReportDue, ReportDueParams, ReportGetParams, ReportHeader, ReportItem,
    ReportJob, ReportList, ReportListParams, ReportOpenParams, ReportOpenState, ReportOpened,
    ReportPeriod, ReportPolicy, ReportPurgeParams, ReportReporter, ReportRowsAdded,
    ReportRowsReadParams, ReportSentParams, ReportSentResult, ReportSummary, ReportSummaryParams,
    ReportsPurged, StoredReportRow, StoredTallyKey, TallyFlushParams, TallyFlushResult, TallyItem,
    TlsFailureDetail, TlsReportRow, TlsRowsParams, TlsTallyKey,
};
pub use search::{
    AccountResolution, AccountTexts, PendingSearchContent, SearchAccountResolveParams,
    SearchExtracted, SearchFailedParams, SearchFailedResult, SearchFailure, SearchIndexItem,
    SearchIndexWriteParams, SearchIndexWritten, SearchKeyGetParams, SearchKeyRecord,
    SearchKeySetParams, SearchLeaf, SearchPending, SearchPendingParams, SearchReindexParams,
    SearchReindexResult, SearchSkipped, SearchTextResolveParams, SearchTexts,
};
pub use sending::{
    IdentityAddress, IdentityCreateParams, IdentityDeleteParams, IdentityListParams, IdentityRow,
    IdentityRows, IdentityUpdateParams, IdentityWritten, JmapRecipient, JmapRecipients,
    JmapRecipientsPage, JmapRecipientsParams, JmapSubmission, JmapSubmissionDeleteParams,
    JmapSubmissionKeys, JmapSubmissionListParams, JmapSubmissionQuery, JmapSubmissions,
    SendingDestroyed, SubmissionUndo,
};
pub use settings::{
    EffectiveSettings, SettingsGetParams, SettingsSetParams, SettingsView, StoredSettings,
};
pub use sieve::{
    JmapSieveActivateParams, JmapSieveActivated, JmapSieveCreateParams, JmapSieveDeleteParams,
    JmapSieveListParams, JmapSieveRow, JmapSieveRows, JmapSieveUpdateParams, JmapSieveWritten,
    SieveActivateParams, SieveActivated, SieveBrokenMarked, SieveBrokenParams, SieveMailbox,
    SievePrepareParams, SievePrepared, SieveRedirect, SieveRedirectListParams, SieveRedirectPage,
    SieveRenameParams, SieveRenamed, SieveScript, SieveScriptDeleted, SieveScriptGetParams,
    SieveScriptItem, SieveScriptListParams, SieveScriptPage, SieveScriptPutParams,
    SieveScriptRefParams, SieveScriptWritten, SieveSeenClaim, SieveSeenClaimParams, SieveSpace,
    SieveSpaceParams, SieveSummary,
};
pub use spam::{
    SpamClaimedSample, SpamFeedbackParams, SpamFeedbackResult, SpamIdentity, SpamIdentityKind,
    SpamKeptSample, SpamLabel, SpamListed, SpamModelClaimParams, SpamModelCommitParams,
    SpamModelCommitted, SpamModelLease, SpamModelRefParams, SpamModelReset, SpamModelStatus,
    SpamModelWriting, SpamPrepareAccount, SpamPrepareParams, SpamPrepared, SpamPreparedAccount,
    SpamPreparedModel, SpamPreparedSettings, SpamReputation, SpamRetrainDue, SpamRetrainDueParams,
    SpamRetrainPage, SpamSampleBatch, SpamSampleClaimParams, SpamSampleCursor, SpamSamplePage,
    SpamSamplePageParams, SpamSampleRecordItem, SpamSampleRecordParams, SpamSampleRecorded,
    SpamSender, SpamSenderAddParams, SpamSenderEntry, SpamSenderKind, SpamSenderListParams,
    SpamSenderPage, SpamSenderRemoveParams, SpamSenderRemoved, SpamSentItem, SpamSentRecordParams,
    SpamSentRecorded, SpamTrainKind, SpamTrainingBacklog, SpamTrainingBacklogParams,
    SpamTrapRecordParams, SpamTrapRecorded, SpamTrapResult,
};
pub(crate) use spam::{
    SpamKeyOpened, SpamKeySetParams, SpamModelKey, SpamModelOpenParams, SpamModelOpened,
};
pub use sts::{
    StsDue, StsDueParams, StsPolicies, StsPolicyGetParams, StsPolicyStoreParams,
    StsPolicyStoreResult, StsServeParams, StsServed, StsStoredPolicy,
};
pub use submission::{
    AttemptResult, AttemptStage, DsnNotify, DsnRequest, DsnReturn, DsnSettings, ForwardReception,
    JmapDeposit, QueuedRecipient, RecipientState, SenderCheck, SenderCheckParams, Submission,
    SubmissionBeginParams, SubmissionCancelParams, SubmissionCanceled, SubmissionCommitParams,
    SubmissionHold, SubmissionOrigin, SubmissionQueued, SubmissionRecipient, SubmissionRefParams,
    SubmissionReleased, SubmissionReservation, SubmissionState, TlsInfo,
};
pub use subscription::{
    Subscription, SubscriptionListParams, SubscriptionPage, SubscriptionSetParams,
    SubscriptionState,
};
pub(crate) use sync::AccountRead;
pub use sync::{
    AccountChange, AccountChangeRow, AccountScope, AccountScopeParams, AccountStatesRow,
    ChangeStates, ChangeStatesParams, EmailGetParams, EmailPart, EmailQueryChanges,
    EmailQueryChangesParams, EmailQueryPage, EmailQueryParams, EmailRow, EmailRows, EmailSortKeys,
    FoundEmail, JmapChanges, JmapChangesParams, JmapMailbox, JmapMailboxes, JmapMailboxesParams,
    JmapStates, MailStates, MailboxChanges, ObjectChange, ObjectChangeRow, RankedEmail,
    SieveBounds, SyncPoint, TenantLimit,
};
pub use types::{MailBytes, MailDatetime, MailRecordId, MailValue};
pub use upload::{
    UploadBeginParams, UploadCommitParams, UploadOpenParams, UploadReleaseParams, UploadReleased,
    UploadReservation, UploadRow, UploadRows, UploadStored, UploadsPurged,
};
pub use vacation::{
    StateChange, Vacation, VacationGetParams, VacationPrepareParams, VacationPrepared,
    VacationRead, VacationReply, VacationSetParams,
};
pub use write::{
    EmailCreateParams, EmailCreatedRow, EmailDestroyParams, EmailDestroyed, EmailUpdateParams,
    EmailUpdated, JmapMailboxChange, JmapMailboxCreateParams, JmapMailboxCreated,
    JmapMailboxDestroyParams, JmapMailboxDestroyed, JmapMailboxUpdateParams, JmapMailboxUpdated,
};
