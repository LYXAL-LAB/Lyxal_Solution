// SPDX-License-Identifier: AGPL-3.0-only

//! Paramètres et résultats des fonctions SurrealQL. Une structure qui porte un nom, un `UID` ou un
//! texte ne les écrit pas dans `Debug`.

mod access;
mod account;
mod book;
mod caller;
mod card;
mod import;
mod settings;
mod types;

pub use access::{
    Access, AccessGrantParams, AccessGranted, AccessLevel, AccessListParams, AccessRevokeParams,
    AccessRevoked, SharedBook, SharedListParams, SharedSet, SharedSetParams,
};
pub use account::{
    Account, AccountBook, AccountChanges, AccountChangesParams, AccountDetailsParams,
    AccountListParams, AccountSeen, BookDetails, BookMark, BookReached, BookSeq,
};
pub(crate) use account::{AccountStep, BooksWritten};
pub(crate) use book::BookDefaultParams;
pub use book::{
    Book, BookCreateParams, BookDeleteParams, BookDeleted, BookGetParams, BookListParams, BookPage,
    BookPlace, BookSummary, BookTransferParams, BookTransferred, BookUpdateParams,
    ContactsHomeParams, ExpectedEntry, HomePropertyParams, HomePropertySet, StoredProperty,
};
pub(crate) use caller::{CallerContext, CallerContextParams};
pub use card::{
    BookChange, BookChanges, Card, CardDeleteParams, CardDeleted, CardGetParams, CardListParams,
    CardMoveParams, CardPage, CardWritten, ChangesParams, CompleteParams, PersonRef,
    SuggestedMember, Suggestion,
};
pub(crate) use card::{
    CardFindParams, CardPutParams, CardScan, CardScanParams, CardStored, CardTexts, FoundCard,
    FoundCards, LightCard, PlacedCard,
};
pub use import::{
    Import, ImportCounts, ImportGetParams, ImportIssue, ImportOpenParams, ImportOpened,
    ImportOptions, ImportState, OnDuplicate, OnSimilar,
};
pub(crate) use import::{
    ImportAction, ImportItem, ImportOutcome, ImportPlan, ImportPlanItem, ImportPlanParams,
    ImportPlanned, ImportProgressParams, ImportPutParams, ImportWritten,
};
pub use settings::{
    ContactsLimits, ContactsSettings, PurgeParams, PurgeStep, SettingsGetParams, SettingsSetParams,
    SyncResetParams,
};
pub use types::{ContactsBytes, ContactsDatetime, ContactsRecordId};
