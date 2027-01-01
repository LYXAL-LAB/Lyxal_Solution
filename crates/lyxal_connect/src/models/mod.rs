//! Contrats publics des fonctions SurrealQL `fn::connect_*` : paramètres (`XxxParams`) et
//! résultats. Les identifiants transmis sont des textes `table:clé` (règle `record` de
//! `lyxal_core`) ; ceux qui sont rendus sont des `RecordId`. Aucun secret : les identifiants des
//! connexions et des applications sont dans `lyxal_secrets`, aux chemins rendus ici.

mod app;
mod audit;
mod catalog;
mod cleanup;
mod connection;
mod definition;
mod host;
mod oauth;
mod operation;
mod package;
mod publish;
mod settings;
mod trigger;
mod types;
mod usage;
mod webhook;

pub use app::{
    AppCreateParams, AppDeleted, AppDiscarded, AppListParams, AppListResult, AppRefParams,
    AppResolveParams, AppResolved, AppSecretDestroyed, AppUpdateParams, AppView,
};
pub use audit::{
    AuditItem, AuditListParams, AuditListResult, AuditVerifyParams, AuditVerifyResult,
};
pub use catalog::{
    CatalogAnnounceParams, CatalogHealth, CatalogPackage, CatalogProgress, CatalogRefusal,
    CatalogRefuseParams, CatalogRefused, CatalogState, CatalogStatus, CatalogStatusParams,
};
pub use cleanup::{
    RemoteCleanupClaimParams, RemoteCleanupClaimed, RemoteCleanupDue, RemoteCleanupDueParams,
    RemoteCleanupItem, RemoteCleanupRecordParams, RemoteCleanupRecorded,
};
pub use connection::{
    AppInstallationParams, AppInstallationRef, ConnectionActivateParams, ConnectionCreateParams,
    ConnectionListParams, ConnectionListResult, ConnectionRefParams, ConnectionTestParams,
    ConnectionUpdateParams, ConnectionView, RefreshHealth, ServiceAccountParams, ServiceAccountRef,
    UsableListParams, UsableListResult,
};
pub use definition::{
    DefinitionGetParams, DefinitionListParams, DefinitionListResult, DefinitionResult,
    DefinitionSummary, DefinitionToggleParams, DefinitionToggleResult, DefinitionVersion,
    DefinitionVersionsParams, DefinitionVersionsResult, OperationGetParams, OperationResult,
    ServiceSummary, SourceGetParams, SourceResult, TriggerSummary,
};
pub use host::{
    DefinitionAuth, DefinitionAuthParams, HealthParams, HealthSummary, RemoteRevokeOutcome,
    RemoteRevokeParams, RemoteRevokeRecorded, WhoamiFunctions,
};
pub use oauth::{
    AuthorizeData, OauthAddressCheckParams, OauthAddressChecked, OauthBeginParams, OauthBegun,
    OauthCompleteParams, OauthCompleted, OauthConsumeParams, OauthConsumed, OauthFailParams,
    OauthFailed, TokenLabel,
};
pub use operation::{
    AccountRef, OperationCall, OperationPrepareParams, OperationPrepared, RefreshClaim,
    RefreshClaimParams, RefreshCompleteParams, RefreshCompleted, RefreshDueItem, RefreshDueList,
    RefreshDueParams, RefreshExtendParams, RefreshExtended, RefreshFailParams, RefreshFailed,
    RefreshReleaseParams, RefreshReleased, UsageTouchParams, UsageTouched,
};
pub use package::{
    InstalledVersion, OperationHit, OperationSearchParams, OperationSearchResult, PackageAction,
    PackageGetParams, PackageListParams, PackageListResult, PackageRegisterParams,
    PackageRegistered, PackageSummary, PackageView,
};
pub use publish::{
    CurrentVersion, InstallAction, PublishBeginParams, PublishBegun, PublishFailParams,
    PublishFailed, PublishOrigin, RegisterResult,
};
pub use settings::{
    HostList, SettingsEffective, SettingsGetParams, SettingsResult, SettingsSetParams,
};
pub use trigger::{
    PollClaim, PollClaimItem, PollClaimParams, PollCommitParams, PollCommitted, PollItem,
    PollRefParams, PollView, TriggerListParams, TriggerListResult, TriggerSubscribeParams,
    TriggerUpdateParams,
};
pub use types::{
    ConnectDatetime, ConnectRecordId, ConnectUuid, ConnectValue, ConnectionState, InboxState,
    Visibility, WebhookState,
};
pub use usage::{
    UsageFlushItem, UsageFlushParams, UsageFlushed, UsageListParams, UsageListResult, UsageRow,
    UsageTotals,
};
pub use webhook::{
    InboxAckParams, InboxGetParams, InboxListParams, InboxListResult, InboxRecordParams,
    InboxRecorded, InboxView, LifecycleEvent, PreviousDueItem, PreviousDueList, PreviousDueParams,
    PreviousOutcome, PreviousRemoved, PreviousRemovedParams, PurgeParams, PurgeResult,
    RemoteDeleteOutcome, RemoteDeleteParams, RemoteDeleteRecorded, RenewDueItem, RenewDueList,
    RenewDueParams, RenewedParams, Subscriber, TeardownItem, TeardownList, TeardownListParams,
    WebhookCallPrepared, WebhookCallTarget, WebhookCreateParams, WebhookCreated,
    WebhookLearnParams, WebhookLearnStep, WebhookLearned, WebhookLifecycleParams,
    WebhookListParams, WebhookListResult, WebhookRefParams, WebhookResolveParams, WebhookResolved,
    WebhookRevealed, WebhookRotateAbortParams, WebhookRotateBeginParams, WebhookRotateBegun,
    WebhookRotateCommitParams, WebhookRotateFinished, WebhookSystemParams, WebhookTeardownParams,
    WebhookView,
};
