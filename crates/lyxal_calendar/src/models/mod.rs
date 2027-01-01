// SPDX-License-Identifier: AGPL-3.0-only

//! Paramètres et résultats des fonctions SurrealQL. Une structure qui porte un nom, un `UID` ou un
//! texte ne les écrit pas dans `Debug`.

mod access;
mod account;
mod caller;
mod collection;
mod feed;
mod import;
mod object;
mod reminder;
mod schedule;
mod settings;
mod types;

pub use access::{
    Access, AccessGrantParams, AccessGranted, AccessLevel, AccessListParams, AccessRevokeParams,
    AccessRevoked, SharedCalendar, SharedListParams, SharedSet, SharedSetParams,
};
pub use account::{
    Account, AccountCalendar, AccountChanges, AccountChangesParams, AccountDetailsParams,
    AccountListParams, CalendarDetails, CalendarMark, CalendarReached, EventPage, EventRef,
    EventRow, ObjectScanParams, ScanMark,
};
pub(crate) use account::{
    EventFindParams, FoundCalendar, FoundEvent, FoundEvents, PersonalSetParams, PersonalWritten,
};
pub(crate) use caller::{CallerContext, CallerContextParams};
pub use collection::{
    Availability, Calendar, CalendarCreateParams, CalendarDeleteParams, CalendarDeleted,
    CalendarGetParams, CalendarHomeParams, CalendarListParams, CalendarPage, CalendarSummary,
    CalendarTransferParams, CalendarTransferred, CalendarUpdateParams, ExpectedEntry,
    StoredProperty,
};
pub use feed::{
    Feed, FeedAuditParams, FeedAudited, FeedCreated, FeedLevel, FeedListParams, FeedPage,
    FeedRevokeParams, FeedRevoked, Feeds,
};
pub(crate) use feed::{
    FeedCreateParams, FeedOpenParams, FeedOpened, FeedTexts, FeedTextsParams, FeedWindow,
    FeedWindowParams,
};
pub use import::{
    Elsewhere, Import, ImportCounts, ImportGetParams, ImportIssue, ImportOpenParams, ImportOpened,
    ImportOptions, ImportState, OnDuplicate,
};
pub(crate) use import::{
    ImportAction, ImportItem, ImportPlan, ImportPlanItem, ImportPlanParams, ImportPlanned,
    ImportProgressParams, ImportPutParams, ImportWritten,
};
pub use object::{
    CalendarChange, CalendarChanges, CalendarObject, ChangesParams, ObjectDeleted, ObjectGetParams,
    ObjectListParams, ObjectMoveParams, ObjectPage, ObjectWritten, PersonRef,
};
pub(crate) use object::{
    FoundObject, FoundObjects, ObjectDeleteParams, ObjectFacts, ObjectPutParams, PersonalValues,
    SealedBytes, SettledProposals,
};
pub(crate) use reminder::{
    AlarmClaimParams, AlarmCommitParams, AlarmCommitted, AlarmFailParams, AlarmFailed, AlarmPage,
    AlarmPageParams, ClaimedAlarm, ClaimedAlarms, FiredAlarm, RemindedPerson,
};
pub use reminder::{RemindersSet, RemindersSetParams};
pub(crate) use schedule::BusyText;
pub(crate) use schedule::{
    BusyAvailability, BusyAvailabilityParams, BusyPeople, BusyPeopleParams, BusyTexts,
    BusyTextsParams, ClaimedMessage, Colleague, FailedMeeting, FailedMessage, InboxGetParams,
    InboxHoursDraft, InboxMessage, InboxSettings, InboxSettingsParams, InboxSettingsSetParams,
    InboxSettingsWritten, MailReceiveParams, MailReceived, MessageClaimParams, MessageFailParams,
    MessageFailed, MessageOutcome, MessageOutcomeParams, MessageSent, MessageSentParams,
    OutgoingMessage, ProposalMeeting, ProposalOpenParams, ProposalSendParams, ProposalSent,
    ProposalTarget, ReceivedMessage, ScheduleApplied, ScheduleApplyParams, ScheduleContext,
    ScheduleContextParams, ScheduleOpenParams, SchedulePeopleParams, ScheduleTarget, ScheduleWrite,
    StatusApplied, StatusApplyParams, StatusOpenParams, TargetObject,
};
pub use schedule::{InboxDeleteParams, InboxDeleted, InboxEntry, InboxListParams, InboxPage};
pub use settings::{
    CalendarLimits, CalendarSettings, PurgeParams, PurgeStep, SettingsGetParams, SettingsSetParams,
    SyncResetParams,
};
pub use types::{CalendarBytes, CalendarDatetime, CalendarPlace, CalendarRecordId};
