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

    /// `fn::calendar_object_put`.
    pub(crate) async fn object_put(&self, params: ObjectPutParams) -> Call<ObjectWritten> {
        self.call_fn_replayed(REPLAY, "calendar_object_put", params)
            .await
    }

    /// `fn::calendar_object_delete`.
    pub async fn object_delete(&self, params: ObjectDeleteParams) -> Call<ObjectDeleted> {
        self.call_fn_replayed(REPLAY, "calendar_object_delete", params)
            .await
    }

    /// `fn::calendar_object_move`.
    pub async fn object_move(&self, params: ObjectMoveParams) -> Call<ObjectWritten> {
        self.call_fn_replayed(REPLAY, "calendar_object_move", params)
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
