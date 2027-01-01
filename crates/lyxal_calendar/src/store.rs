// SPDX-License-Identifier: AGPL-3.0-only

//! Appels des fonctions SurrealQL, un par ligne. La session du client dit qui appelle.

use crate::models::*;
use async_trait::async_trait;
use lyxal_surreal::{ConflictReplay, LyxalSurrealCall, LyxalSurrealError, SurrealPool};
use surrealdb::{engine::any::Any, Surreal};

type Call<T> = Result<T, LyxalSurrealError>;

/// Deux écritures d'un même agenda se heurtent sur sa ligne.
const REPLAY: ConflictReplay = ConflictReplay::new(8);

/// Store de `lyxal_calendar` : session d'une personne, ou session système de l'hôte.
#[derive(Clone)]
pub struct CalendarStore {
    db: SurrealPool,
}

#[async_trait]
impl LyxalSurrealCall for CalendarStore {
    fn surreal_client(&self) -> &Surreal<Any> {
        self.db.client()
    }
}

impl CalendarStore {
    /// Store sur une connexion ou un pool.
    pub fn new(db: impl Into<SurrealPool>) -> Self {
        Self { db: db.into() }
    }

    /// `fn::auth_context` : personne et organisation de la session.
    pub(crate) async fn caller_context(&self) -> Call<CallerContext> {
        self.call_fn("auth_context", CallerContextParams {}).await
    }

    /// `fn::calendar_home_open` : agendas de la personne, un premier créé si elle n'en a aucun.
    pub async fn home_open(&self, params: CalendarHomeParams) -> Call<Vec<Calendar>> {
        self.call_fn_replayed(REPLAY, "calendar_home_open", params)
            .await
    }

    /// `fn::calendar_collection_get`.
    pub async fn collection_get(&self, params: CalendarGetParams) -> Call<Calendar> {
        self.call_fn("calendar_collection_get", params).await
    }

    /// `fn::calendar_collection_create`.
    pub async fn collection_create(&self, params: CalendarCreateParams) -> Call<Calendar> {
        self.call_fn_replayed(REPLAY, "calendar_collection_create", params)
            .await
    }

    /// `fn::calendar_collection_update`.
    pub async fn collection_update(&self, params: CalendarUpdateParams) -> Call<Calendar> {
        self.call_fn_replayed(REPLAY, "calendar_collection_update", params)
            .await
    }

    /// `fn::calendar_collection_delete`.
    pub async fn collection_delete(&self, params: CalendarDeleteParams) -> Call<CalendarDeleted> {
        self.call_fn_replayed(REPLAY, "calendar_collection_delete", params)
            .await
    }

    /// `fn::calendar_access_grant`.
    pub async fn access_grant(&self, params: AccessGrantParams) -> Call<AccessGranted> {
        self.call_fn_replayed(REPLAY, "calendar_access_grant", params)
            .await
    }

    /// `fn::calendar_access_revoke`.
    pub async fn access_revoke(&self, params: AccessRevokeParams) -> Call<AccessRevoked> {
        self.call_fn_replayed(REPLAY, "calendar_access_revoke", params)
            .await
    }

    /// `fn::calendar_access_list`.
    pub async fn access_list(&self, params: AccessListParams) -> Call<Vec<Access>> {
        self.call_fn("calendar_access_list", params).await
    }

    /// `fn::calendar_shared_list`.
    pub async fn shared_list(&self, params: SharedListParams) -> Call<Vec<SharedCalendar>> {
        self.call_fn("calendar_shared_list", params).await
    }

    /// `fn::calendar_shared_set`.
    pub async fn shared_set(&self, params: SharedSetParams) -> Call<SharedSet> {
        self.call_fn_replayed(REPLAY, "calendar_shared_set", params)
            .await
    }

    /// `fn::calendar_collection_list` (administrateur).
    pub async fn collection_list(&self, params: CalendarListParams) -> Call<CalendarPage> {
        self.call_fn("calendar_collection_list", params).await
    }

    /// `fn::calendar_collection_transfer` (administrateur).
    pub async fn collection_transfer(
        &self,
        params: CalendarTransferParams,
    ) -> Call<CalendarTransferred> {
        self.call_fn_replayed(REPLAY, "calendar_collection_transfer", params)
            .await
    }

    /// `fn::calendar_object_get_many`.
    pub(crate) async fn object_get_many(&self, params: ObjectGetParams) -> Call<FoundObjects> {
        self.call_fn("calendar_object_get_many", params).await
    }

    /// `fn::calendar_object_list`.
    pub async fn object_list(&self, params: ObjectListParams) -> Call<ObjectPage> {
        self.call_fn("calendar_object_list", params).await
    }

    /// `fn::calendar_changes`.
    pub async fn changes(&self, params: ChangesParams) -> Call<CalendarChanges> {
        self.call_fn("calendar_changes", params).await
    }

    /// `fn::calendar_account_list`.
    pub async fn account_list(&self, params: AccountListParams) -> Call<Vec<Account>> {
        self.call_fn("calendar_account_list", params).await
    }

    /// `fn::calendar_account_details`.
    pub async fn account_details(
        &self,
        params: AccountDetailsParams,
    ) -> Call<Vec<CalendarDetails>> {
        self.call_fn("calendar_account_details", params).await
    }

    /// `fn::calendar_account_changes`.
    pub async fn account_changes(&self, params: AccountChangesParams) -> Call<AccountChanges> {
        self.call_fn("calendar_account_changes", params).await
    }

    /// `fn::calendar_object_scan`.
    pub async fn object_scan(&self, params: ObjectScanParams) -> Call<EventPage> {
        self.call_fn("calendar_object_scan", params).await
    }

    /// `fn::calendar_object_find`.
    pub(crate) async fn object_find(&self, params: EventFindParams) -> Call<FoundEvents> {
        self.call_fn("calendar_object_find", params).await
    }

    /// `fn::calendar_personal_set`.
    pub(crate) async fn personal_set(&self, params: PersonalSetParams) -> Call<PersonalWritten> {
        self.call_fn_replayed(REPLAY, "calendar_personal_set", params)
            .await
    }

    /// `fn::calendar_object_put`.
    pub(crate) async fn object_put(&self, params: ObjectPutParams) -> Call<ObjectWritten> {
        self.call_fn_replayed(REPLAY, "calendar_object_put", params)
            .await
    }

    /// `fn::calendar_object_delete`.
    pub(crate) async fn object_delete(&self, params: ObjectDeleteParams) -> Call<ObjectDeleted> {
        self.call_fn_replayed(REPLAY, "calendar_object_delete", params)
            .await
    }

    /// `fn::calendar_object_move`.
    pub async fn object_move(&self, params: ObjectMoveParams) -> Call<ObjectWritten> {
        self.call_fn_replayed(REPLAY, "calendar_object_move", params)
            .await
    }

    /// `fn::calendar_schedule_context`.
    pub(crate) async fn schedule_context(
        &self,
        params: ScheduleContextParams,
    ) -> Call<ScheduleContext> {
        self.call_fn("calendar_schedule_context", params).await
    }

    /// `fn::calendar_schedule_people`.
    pub(crate) async fn schedule_people(
        &self,
        params: SchedulePeopleParams,
    ) -> Call<Vec<Colleague>> {
        self.call_fn("calendar_schedule_people", params).await
    }

    /// `fn::calendar_busy_people`.
    pub(crate) async fn busy_people(&self, params: BusyPeopleParams) -> Call<BusyPeople> {
        self.call_fn("calendar_busy_people", params).await
    }

    /// `fn::calendar_busy_availability`.
    pub(crate) async fn busy_availability(
        &self,
        params: BusyAvailabilityParams,
    ) -> Call<BusyAvailability> {
        self.call_fn("calendar_busy_availability", params).await
    }

    /// `fn::calendar_busy_texts`.
    pub(crate) async fn busy_texts(&self, params: BusyTextsParams) -> Call<BusyTexts> {
        self.call_fn("calendar_busy_texts", params).await
    }

    /// `fn::calendar_message_claim`.
    pub(crate) async fn message_claim(
        &self,
        params: MessageClaimParams,
    ) -> Call<Vec<ClaimedMessage>> {
        self.call_fn_replayed(REPLAY, "calendar_message_claim", params)
            .await
    }

    /// `fn::calendar_schedule_open`.
    pub(crate) async fn schedule_open(&self, params: ScheduleOpenParams) -> Call<ScheduleTarget> {
        self.call_fn_replayed(REPLAY, "calendar_schedule_open", params)
            .await
    }

    /// `fn::calendar_schedule_apply`.
    pub(crate) async fn schedule_apply(
        &self,
        params: ScheduleApplyParams,
    ) -> Call<ScheduleApplied> {
        self.call_fn_replayed(REPLAY, "calendar_schedule_apply", params)
            .await
    }

    /// `fn::calendar_proposal_open`.
    pub(crate) async fn proposal_open(&self, params: ProposalOpenParams) -> Call<ProposalMeeting> {
        self.call_fn("calendar_proposal_open", params).await
    }

    /// `fn::calendar_proposal_send`.
    pub(crate) async fn proposal_send(&self, params: ProposalSendParams) -> Call<ProposalSent> {
        self.call_fn_replayed(REPLAY, "calendar_proposal_send", params)
            .await
    }

    /// `fn::calendar_message_fail`.
    pub(crate) async fn message_fail(&self, params: MessageFailParams) -> Call<MessageFailed> {
        self.call_fn_replayed(REPLAY, "calendar_message_fail", params)
            .await
    }

    /// `fn::calendar_message_sent`.
    pub(crate) async fn message_sent(&self, params: MessageSentParams) -> Call<MessageSent> {
        self.call_fn_replayed(REPLAY, "calendar_message_sent", params)
            .await
    }

    /// `fn::calendar_message_outcome`.
    pub(crate) async fn message_outcome(
        &self,
        params: MessageOutcomeParams,
    ) -> Call<MessageOutcome> {
        self.call_fn_replayed(REPLAY, "calendar_message_outcome", params)
            .await
    }

    /// `fn::calendar_mail_receive`.
    pub(crate) async fn mail_receive(&self, params: MailReceiveParams) -> Call<MailReceived> {
        self.call_fn_replayed(REPLAY, "calendar_mail_receive", params)
            .await
    }

    /// `fn::calendar_status_open`.
    pub(crate) async fn status_open(&self, params: StatusOpenParams) -> Call<Vec<FailedMeeting>> {
        self.call_fn_replayed(REPLAY, "calendar_status_open", params)
            .await
    }

    /// `fn::calendar_status_apply`.
    pub(crate) async fn status_apply(&self, params: StatusApplyParams) -> Call<StatusApplied> {
        self.call_fn_replayed(REPLAY, "calendar_status_apply", params)
            .await
    }

    /// `fn::calendar_inbox_list`.
    pub async fn inbox_list(&self, params: InboxListParams) -> Call<InboxPage> {
        self.call_fn("calendar_inbox_list", params).await
    }

    /// `fn::calendar_inbox_get`.
    pub(crate) async fn inbox_get(&self, params: InboxGetParams) -> Call<Vec<InboxMessage>> {
        self.call_fn("calendar_inbox_get", params).await
    }

    /// `fn::calendar_inbox_delete`.
    pub async fn inbox_delete(&self, params: InboxDeleteParams) -> Call<InboxDeleted> {
        self.call_fn_replayed(REPLAY, "calendar_inbox_delete", params)
            .await
    }

    /// `fn::calendar_inbox_settings`.
    pub(crate) async fn inbox_settings(&self, params: InboxSettingsParams) -> Call<InboxSettings> {
        self.call_fn("calendar_inbox_settings", params).await
    }

    /// `fn::calendar_inbox_settings_set`.
    pub(crate) async fn inbox_settings_set(
        &self,
        params: InboxSettingsSetParams,
    ) -> Call<InboxSettingsWritten> {
        self.call_fn_replayed(REPLAY, "calendar_inbox_settings_set", params)
            .await
    }

    /// `fn::calendar_settings_get`.
    pub async fn settings_get(&self, params: SettingsGetParams) -> Call<CalendarSettings> {
        self.call_fn("calendar_settings_get", params).await
    }

    /// `fn::calendar_settings_set`.
    pub async fn settings_set(&self, params: SettingsSetParams) -> Call<CalendarSettings> {
        self.call_fn_replayed(REPLAY, "calendar_settings_set", params)
            .await
    }

    /// `fn::calendar_import_open`.
    pub async fn import_open(&self, params: ImportOpenParams) -> Call<ImportOpened> {
        self.call_fn_replayed(REPLAY, "calendar_import_open", params)
            .await
    }

    /// `fn::calendar_import_plan`.
    pub(crate) async fn import_plan(&self, params: ImportPlanParams) -> Call<ImportPlan> {
        self.call_fn("calendar_import_plan", params).await
    }

    /// `fn::calendar_object_put_many`.
    pub(crate) async fn object_put_many(&self, params: ImportPutParams) -> Call<ImportWritten> {
        self.call_fn_replayed(REPLAY, "calendar_object_put_many", params)
            .await
    }

    /// `fn::calendar_reminders_set`.
    pub async fn reminders_set(&self, params: RemindersSetParams) -> Call<RemindersSet> {
        self.call_fn_replayed(REPLAY, "calendar_reminders_set", params)
            .await
    }

    /// `fn::calendar_alarm_claim`.
    pub(crate) async fn alarm_claim(&self, params: AlarmClaimParams) -> Call<ClaimedAlarms> {
        self.call_fn_replayed(REPLAY, "calendar_alarm_claim", params)
            .await
    }

    /// `fn::calendar_alarm_page`.
    pub(crate) async fn alarm_page(&self, params: AlarmPageParams) -> Call<AlarmPage> {
        self.call_fn("calendar_alarm_page", params).await
    }

    /// `fn::calendar_alarm_commit`.
    pub(crate) async fn alarm_commit(&self, params: AlarmCommitParams) -> Call<AlarmCommitted> {
        self.call_fn_replayed(REPLAY, "calendar_alarm_commit", params)
            .await
    }

    /// `fn::calendar_alarm_fail`.
    pub(crate) async fn alarm_fail(&self, params: AlarmFailParams) -> Call<AlarmFailed> {
        self.call_fn_replayed(REPLAY, "calendar_alarm_fail", params)
            .await
    }

    /// `fn::calendar_import_progress`.
    pub(crate) async fn import_progress(&self, params: ImportProgressParams) -> Call<ImportOpened> {
        self.call_fn_replayed(REPLAY, "calendar_import_progress", params)
            .await
    }

    /// `fn::calendar_import_get`.
    pub async fn import_get(&self, params: ImportGetParams) -> Call<Import> {
        self.call_fn("calendar_import_get", params).await
    }

    /// `fn::calendar_feed_create`.
    pub(crate) async fn feed_create(&self, params: FeedCreateParams) -> Call<FeedCreated> {
        self.call_fn_replayed(REPLAY, "calendar_feed_create", params)
            .await
    }

    /// `fn::calendar_feed_list`.
    pub async fn feed_list(&self, params: FeedListParams) -> Call<Feeds> {
        self.call_fn("calendar_feed_list", params).await
    }

    /// `fn::calendar_feed_revoke`.
    pub async fn feed_revoke(&self, params: FeedRevokeParams) -> Call<FeedRevoked> {
        self.call_fn_replayed(REPLAY, "calendar_feed_revoke", params)
            .await
    }

    /// `fn::calendar_feed_audit` (administrateur).
    pub async fn feed_audit(&self, params: FeedAuditParams) -> Call<FeedPage> {
        self.call_fn("calendar_feed_audit", params).await
    }

    /// `fn::calendar_feed_open`.
    pub(crate) async fn feed_open(&self, params: FeedOpenParams) -> Call<FeedOpened> {
        self.call_fn_replayed(REPLAY, "calendar_feed_open", params)
            .await
    }

    /// `fn::calendar_feed_window`.
    pub(crate) async fn feed_window(&self, params: FeedWindowParams) -> Call<FeedWindow> {
        self.call_fn("calendar_feed_window", params).await
    }

    /// `fn::calendar_feed_texts`.
    pub(crate) async fn feed_texts(&self, params: FeedTextsParams) -> Call<FeedTexts> {
        self.call_fn("calendar_feed_texts", params).await
    }

    /// `fn::calendar_purge`.
    pub async fn purge(&self, params: PurgeParams) -> Call<PurgeStep> {
        self.call_fn_replayed(REPLAY, "calendar_purge", params)
            .await
    }

    /// `fn::calendar_sync_reset`.
    pub async fn sync_reset(&self, params: SyncResetParams) -> Call<PurgeStep> {
        self.call_fn_replayed(REPLAY, "calendar_sync_reset", params)
            .await
    }
}
