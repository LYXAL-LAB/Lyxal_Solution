// SPDX-License-Identifier: AGPL-3.0-only

//! Appels des fonctions SurrealQL, un par ligne. La session du client dit qui appelle.

use crate::models::*;
use async_trait::async_trait;
use lyxal_surreal::{ConflictReplay, LyxalSurrealCall, LyxalSurrealError, SurrealPool};
use surrealdb::{engine::any::Any, Surreal};

type Call<T> = Result<T, LyxalSurrealError>;

/// Deux écritures d'un même carnet se heurtent sur sa ligne.
const REPLAY: ConflictReplay = ConflictReplay::new(8);

/// Store de `lyxal_contacts` : session d'une personne, ou session système de l'hôte.
#[derive(Clone)]
pub struct ContactsStore {
    db: SurrealPool,
}

#[async_trait]
impl LyxalSurrealCall for ContactsStore {
    fn surreal_client(&self) -> &Surreal<Any> {
        self.db.client()
    }
}

impl ContactsStore {
    /// Store sur une connexion ou un pool.
    pub fn new(db: impl Into<SurrealPool>) -> Self {
        Self { db: db.into() }
    }

    /// `fn::auth_context` (contrat public de `lyxal_auth`) : personne de la session.
    pub(crate) async fn caller_context(&self) -> Call<CallerContext> {
        self.call_fn("auth_context", CallerContextParams {}).await
    }

    /// `fn::contacts_home_open` : carnets de la personne, un premier créé si elle n'en a aucun.
    pub async fn home_open(&self, params: ContactsHomeParams) -> Call<Vec<Book>> {
        self.call_fn_replayed(REPLAY, "contacts_home_open", params)
            .await
    }

    /// `fn::contacts_book_get`.
    pub async fn book_get(&self, params: BookGetParams) -> Call<Book> {
        self.call_fn("contacts_book_get", params).await
    }

    /// `fn::contacts_book_create`.
    pub async fn book_create(&self, params: BookCreateParams) -> Call<Book> {
        self.call_fn_replayed(REPLAY, "contacts_book_create", params)
            .await
    }

    /// `fn::contacts_home_property_set`.
    pub async fn home_property_set(&self, params: HomePropertyParams) -> Call<HomePropertySet> {
        self.call_fn_replayed(REPLAY, "contacts_home_property_set", params)
            .await
    }

    /// `fn::contacts_book_update`.
    pub async fn book_update(&self, params: BookUpdateParams) -> Call<Book> {
        self.call_fn_replayed(REPLAY, "contacts_book_update", params)
            .await
    }

    /// `fn::contacts_book_delete`.
    pub async fn book_delete(&self, params: BookDeleteParams) -> Call<BookDeleted> {
        self.call_fn_replayed(REPLAY, "contacts_book_delete", params)
            .await
    }

    /// `fn::contacts_book_create`, avec un compte nommé.
    pub(crate) async fn account_book_create(&self, params: BookCreateParams) -> Call<BooksWritten> {
        self.call_fn_replayed(REPLAY, "contacts_book_create", params)
            .await
    }

    /// `fn::contacts_book_update`, avec un compte nommé.
    pub(crate) async fn account_book_update(&self, params: BookUpdateParams) -> Call<BooksWritten> {
        self.call_fn_replayed(REPLAY, "contacts_book_update", params)
            .await
    }

    /// `fn::contacts_book_delete`, avec un compte nommé.
    pub(crate) async fn account_book_delete(&self, params: BookDeleteParams) -> Call<BooksWritten> {
        self.call_fn_replayed(REPLAY, "contacts_book_delete", params)
            .await
    }

    /// `fn::contacts_book_default_set`, avec un compte nommé.
    pub(crate) async fn account_book_default(
        &self,
        params: BookDefaultParams,
    ) -> Call<BooksWritten> {
        self.call_fn_replayed(REPLAY, "contacts_book_default_set", params)
            .await
    }

    /// `fn::contacts_access_grant`.
    pub async fn access_grant(&self, params: AccessGrantParams) -> Call<AccessGranted> {
        self.call_fn_replayed(REPLAY, "contacts_access_grant", params)
            .await
    }

    /// `fn::contacts_access_revoke`.
    pub async fn access_revoke(&self, params: AccessRevokeParams) -> Call<AccessRevoked> {
        self.call_fn_replayed(REPLAY, "contacts_access_revoke", params)
            .await
    }

    /// `fn::contacts_access_list`.
    pub async fn access_list(&self, params: AccessListParams) -> Call<Vec<Access>> {
        self.call_fn("contacts_access_list", params).await
    }

    /// `fn::contacts_shared_list`.
    pub async fn shared_list(&self, params: SharedListParams) -> Call<Vec<SharedBook>> {
        self.call_fn("contacts_shared_list", params).await
    }

    /// `fn::contacts_shared_set`.
    pub async fn shared_set(&self, params: SharedSetParams) -> Call<SharedSet> {
        self.call_fn_replayed(REPLAY, "contacts_shared_set", params)
            .await
    }

    /// `fn::contacts_book_list` (administrateur).
    pub async fn book_list(&self, params: BookListParams) -> Call<BookPage> {
        self.call_fn("contacts_book_list", params).await
    }

    /// `fn::contacts_book_transfer` (administrateur).
    pub async fn book_transfer(&self, params: BookTransferParams) -> Call<BookTransferred> {
        self.call_fn_replayed(REPLAY, "contacts_book_transfer", params)
            .await
    }

    /// `fn::contacts_card_get_many`.
    pub(crate) async fn card_get_many(&self, params: CardGetParams) -> Call<FoundCards> {
        self.call_fn("contacts_card_get_many", params).await
    }

    /// `fn::contacts_card_find`.
    pub(crate) async fn card_find(&self, params: CardFindParams) -> Call<CardTexts> {
        self.call_fn("contacts_card_find", params).await
    }

    /// `fn::contacts_card_scan`.
    pub(crate) async fn card_scan(&self, params: CardScanParams) -> Call<CardScan> {
        self.call_fn("contacts_card_scan", params).await
    }

    /// `fn::contacts_card_list`.
    pub async fn card_list(&self, params: CardListParams) -> Call<CardPage> {
        self.call_fn("contacts_card_list", params).await
    }

    /// `fn::contacts_complete`.
    pub async fn complete(&self, params: CompleteParams) -> Call<Vec<Suggestion>> {
        self.call_fn("contacts_complete", params).await
    }

    /// `fn::contacts_changes`.
    pub async fn changes(&self, params: ChangesParams) -> Call<BookChanges> {
        self.call_fn("contacts_changes", params).await
    }

    /// `fn::contacts_account_list`.
    pub async fn account_list(&self, params: AccountListParams) -> Call<Vec<Account>> {
        self.call_fn("contacts_account_list", params).await
    }

    /// `fn::contacts_account_details`.
    pub async fn account_details(&self, params: AccountDetailsParams) -> Call<Vec<BookDetails>> {
        self.call_fn("contacts_account_details", params).await
    }

    /// `fn::contacts_account_changes`.
    pub async fn account_changes(&self, params: AccountChangesParams) -> Call<AccountChanges> {
        self.call_fn("contacts_account_changes", params).await
    }

    /// `fn::contacts_card_put`.
    pub(crate) async fn card_put(&self, params: CardPutParams) -> Call<CardStored> {
        self.call_fn_replayed(REPLAY, "contacts_card_put", params)
            .await
    }

    /// `fn::contacts_card_delete`.
    pub async fn card_delete(&self, params: CardDeleteParams) -> Call<CardDeleted> {
        self.call_fn_replayed(REPLAY, "contacts_card_delete", params)
            .await
    }

    /// `fn::contacts_card_move`.
    pub async fn card_move(&self, params: CardMoveParams) -> Call<CardWritten> {
        self.call_fn_replayed(REPLAY, "contacts_card_move", params)
            .await
    }

    /// `fn::contacts_settings_get`.
    pub async fn settings_get(&self, params: SettingsGetParams) -> Call<ContactsSettings> {
        self.call_fn("contacts_settings_get", params).await
    }

    /// `fn::contacts_settings_set`.
    pub async fn settings_set(&self, params: SettingsSetParams) -> Call<ContactsSettings> {
        self.call_fn_replayed(REPLAY, "contacts_settings_set", params)
            .await
    }

    /// `fn::contacts_import_open`.
    pub async fn import_open(&self, params: ImportOpenParams) -> Call<ImportOpened> {
        self.call_fn_replayed(REPLAY, "contacts_import_open", params)
            .await
    }

    /// `fn::contacts_import_plan`.
    pub(crate) async fn import_plan(&self, params: ImportPlanParams) -> Call<ImportPlan> {
        self.call_fn("contacts_import_plan", params).await
    }

    /// `fn::contacts_card_put_many`.
    pub(crate) async fn card_put_many(&self, params: ImportPutParams) -> Call<ImportWritten> {
        self.call_fn_replayed(REPLAY, "contacts_card_put_many", params)
            .await
    }

    /// `fn::contacts_import_progress`.
    pub(crate) async fn import_progress(&self, params: ImportProgressParams) -> Call<ImportOpened> {
        self.call_fn_replayed(REPLAY, "contacts_import_progress", params)
            .await
    }

    /// `fn::contacts_import_get`.
    pub async fn import_get(&self, params: ImportGetParams) -> Call<Import> {
        self.call_fn("contacts_import_get", params).await
    }

    /// `fn::contacts_purge`.
    pub async fn purge(&self, params: PurgeParams) -> Call<PurgeStep> {
        self.call_fn_replayed(REPLAY, "contacts_purge", params)
            .await
    }

    /// `fn::contacts_sync_reset`.
    pub async fn sync_reset(&self, params: SyncResetParams) -> Call<PurgeStep> {
        self.call_fn_replayed(REPLAY, "contacts_sync_reset", params)
            .await
    }
}
