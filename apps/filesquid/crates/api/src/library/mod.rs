//! Library domain commands and queries: FileSquid's application meaning for libraries,
//! collections, virtual collections, membership, the hide and delete policy and paged
//! listing (API-S-019, Task CL-0.2).
//!
//! Every host runs the same meaning through [`LibraryService`]
//! ([API-S-006](../../resources/srs.md)): the service checks and plans each versioned
//! [`CommandRequest`] or [`QueryRequest`] and hands storage to the host's injected
//! [`LibraryCatalog`]. This module does no storage I/O and holds no filesystem path or SQL;
//! [`MemoryCatalog`] is the in-memory reference catalog for tests and for hosts without a
//! database. The vocabulary is F-049's: library, collection, virtual collection and **file**.
//!
//! Rules every host gets from here:
//!
//! - New identifiers are UUID v4 from the OS CSPRNG ([`mint_uuid_v4`], CORE-S-001).
//! - A command names its library; anything it references must belong to that library, or
//!   the command is `not_found`. A stale expected revision is `conflict` and changes
//!   nothing; a new library is created at [`NEW_LIBRARY_REVISION`].
//! - A repeated operation ID of a command that changed something answers its first outcome
//!   without a second change; a command that changes nothing stores no receipt, so its retry
//!   is planned again.
//! - Deleting a collection deletes its files in place with it (ADR 041 Decision 8); deleting
//!   a virtual collection keeps its files; removing a file from a virtual collection keeps
//!   its collection and other memberships. No file is ever "unfiled".
//! - A restore puts a file back in its object and logical path, in a new "untitled
//!   collection" when its home collection is gone (ADR 041 Decision 9).
//! - A deleted file is recoverable until its purge-after time, [`RECOVERABLE_DAYS`] days by
//!   default; an earlier permanent deletion needs a [`PurgeConfirmation`] of the exact scope. Ordinary listings never show hidden or
//!   deleted files.
//! - Every commit that changes something carries one redacted journal entry for the host to
//!   store in the same transaction; a command that changes nothing stores no journal entry,
//!   receipt or OCFL version (owner decision, 2026-10-19); refused commands are journaled
//!   once as `failed` through the bounded journal queue that every [`LibraryService`] holds.

/// `tracing` target of this module's stdout-only diagnostics. They are logged at INFO under a
/// target outside `filesquid::activity`, so the journal layer does not record them and each
/// failure reaches the activity journal exactly once, through the service.
const LOG_TARGET: &str = "filesquid::library";

mod announce;
mod catalog;
mod command;
mod error;
mod expiry;
mod ids;
mod memory;
mod plan;
mod policy;
mod profile_apply;
mod profile_catalog;
mod query;
pub mod route;
mod schedule;
mod service;
mod settings;

pub(crate) use announce::{navigation_parents, NavigationParents};
pub use catalog::{
    CatalogChange, CatalogCommit, CatalogError, CommitReceipt, FileEntry, FileListing, FileScope,
    Keyed, LibraryCatalog, LibraryRecord, LibraryState, PageKey, COLLECTION_HOLDS_FILES,
};
pub use command::{
    CommandRequest, CommandResult, LibraryCommand, RestoredInto, MAX_EXPRESSION_BYTES,
    MAX_FILES_PER_COMMAND, MAX_NAME_BYTES, MAX_UNTITLED_TITLES, NEW_LIBRARY_REVISION,
    UNTITLED_COLLECTION_TITLE,
};
pub use error::LibraryError;
pub use expiry::{
    ExpiryReport, ObjectPurger, PendingPurge, EXPIRY_JOB_KIND, EXPIRY_OBJECT_OPERATION,
    EXPIRY_OPERATION, MAX_EXPIRY_FILES, MAX_EXPIRY_SCAN, MAX_PENDING_PURGES,
};
pub use ids::{is_uuid_v4, mint_uuid_v4};
pub use memory::MemoryCatalog;
pub use policy::{
    is_expiry_interval, is_retention, Deletion, DeletionCause, DeletionPolicy, ExpiryMode,
    FileState, PurgeConfirmation, VisibilityFilter, DEFAULT_EXPIRY_INTERVAL_MINUTES,
    MAX_EXPIRY_INTERVAL_MINUTES, MAX_RETENTION_DAYS, MIN_EXPIRY_INTERVAL_MINUTES,
    MIN_RETENTION_DAYS, RECOVERABLE_DAYS,
};
pub use profile_catalog::ProfileCatalog;
pub use query::{Cursor, LibraryQuery, Page, QueryAnswer, QueryRequest};
pub use schedule::ExpirySchedule;
pub use service::LibraryService;
pub use settings::{InstallationSettings, MemorySettings, RetentionSettings, SETTINGS_OPERATION};
