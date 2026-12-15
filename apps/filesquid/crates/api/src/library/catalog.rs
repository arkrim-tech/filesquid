//! The library catalog port that every host injects (API-S-006, API-S-008, API-S-019).
//!
//! `filesquid-api` decides what a library command means; the host's [`LibraryCatalog`]
//! stores it. A host implementation (SQLite on the desktop, PostgreSQL on the server, the
//! encrypted replica in the browser) reads records and applies a [`CatalogCommit`]
//! atomically, in the order [`LibraryCatalog::commit`] states: answer a stored receipt of the
//! operation ID first, then check the create or revision rule, apply every [`CatalogChange`],
//! commit the change as one OCFL version through the `filesquid-ocfl` change model
//! (API-S-008), store the commit's journal entry and receipt in the same transaction, and
//! answer the library's new revision. A commit with no change (a command that changed
//! nothing) is checked against the revision rule like any other, then stores nothing: no
//! receipt, no journal entry and no OCFL version (owner decision, 2026-10-19); it answers
//! the current revision. Listing
//! methods page by [`PageKey`] in ascending (order, ID) order. No method takes or answers a
//! filesystem path or SQL.

use super::policy::{Deletion, FileState, VisibilityFilter};
use crate::journal::JournalEntry;
use crate::operation::{ExpectedRevision, OperationId};
use filesquid_core::{
    Collection, CollectionId, File, FileId, Folder, FolderId, Library, LibraryId, RepositoryId,
    VirtualCollection, VirtualCollectionId, VirtualMembership,
};
use serde::{Deserialize, Serialize};

/// A library and its name. The name is shown to people and never journaled.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryRecord {
    /// The library and its repository.
    pub library: Library,
    /// Name shown to people.
    pub name: String,
}

/// A library record with its current revision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryState {
    /// The library record.
    pub record: LibraryRecord,
    /// Opaque revision token; the expected revision of the next command.
    pub revision: String,
    /// The library's own retention period of deleted files, in days, when the owner set one;
    /// the installation default ([`crate::library::RECOVERABLE_DAYS`]) applies otherwise
    /// (ADR 041 Decision 10). It is kept in the library's collection snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retention_days: Option<u32>,
}

/// A file with its hide and delete state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    /// The file (identifier, library and home collection).
    pub file: File,
    /// Hidden flag and recoverable deletion.
    pub state: FileState,
    /// The title its home collection had when that collection was deleted, kept so the
    /// Recently deleted view still names it ("Was in", mockup 16); `None` while the home
    /// collection exists (ADR 041 Decisions 8 and 9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_home_title: Option<String>,
}

impl FileEntry {
    /// A file with `state` whose home collection exists. Pure.
    pub fn new(file: File, state: FileState) -> Self {
        Self {
            file,
            state,
            removed_home_title: None,
        }
    }
}

/// Position of an item in a listing: ascending `order`, then ascending `id`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PageKey {
    /// Primary sort value (creation sequence or membership order key).
    pub order: i64,
    /// Opaque identifier of the item; breaks ties.
    pub id: String,
}

/// A listed item with its position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keyed<T> {
    /// Position of the item in its listing.
    pub key: PageKey,
    /// The item.
    pub item: T,
}

/// Which files a file listing covers.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "scope", rename_all = "snake_case")]
pub enum FileScope {
    /// Every file of the library.
    Library,
    /// Files whose bytes live in one collection.
    Collection {
        /// The home collection.
        collection_id: CollectionId,
    },
    /// Members of one virtual collection, in membership order.
    VirtualCollection {
        /// The virtual collection.
        virtual_collection_id: VirtualCollectionId,
    },
}

/// A file listing: library, scope and view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileListing {
    /// The library.
    pub library_id: LibraryId,
    /// Which files.
    pub scope: FileScope,
    /// Ordinary, hidden or deleted view.
    pub visibility: VisibilityFilter,
}

/// The failure detail of a commit that removes a collection still holding a file that is not
/// deleted without deleting its files first ([`CatalogChange::RemoveCollection`]).
pub const COLLECTION_HOLDS_FILES: &str =
    "a removed collection still holds files that are not deleted";

/// One change of a [`CatalogCommit`]. A host applies all of a commit's changes or none.
/// [`CatalogChange::CreateLibrary`] may appear only as the first change of a commit, at
/// most once, and only for the commit's own library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogChange {
    /// Store a new library record.
    CreateLibrary(LibraryRecord),
    /// Store a collection, replacing one with the same identifier.
    PutCollection(Collection),
    /// Remove a collection record. Its files stay in place, deleted by the
    /// [`CatalogChange::DeleteCollectionFiles`] the same commit carries before it; a host
    /// refuses the commit ([`COLLECTION_HOLDS_FILES`]) when the collection still holds a file
    /// that is not deleted.
    RemoveCollection(CollectionId),
    /// Mark every file whose home is the collection and that is not already deleted as
    /// recoverably deleted with `deletion`; a file already deleted keeps its earlier times.
    /// Every file of the collection, deleted before or now, keeps `title` as its
    /// [`FileEntry::removed_home_title`]. Nothing is moved: each file keeps its home
    /// collection identifier and logical path (owner decision 2026-10-22, ADR 041 Decision
    /// 8). Only the catalog knows which files these are, so a host adds their snapshot
    /// entities to the commit's version.
    DeleteCollectionFiles {
        /// The collection whose files are deleted.
        collection_id: CollectionId,
        /// The deletion record of the files it newly deletes.
        deletion: Deletion,
        /// The collection's title, kept by its files.
        title: String,
    },
    /// Give a file whose home collection is gone the home `collection_id` (a collection the
    /// same commit creates) at its own logical path, clearing its removed home title; the
    /// restore of ADR 041 Decision 9. A host refuses the commit when that path is taken.
    RehomeFile {
        /// The file.
        file_id: FileId,
        /// Its new home collection.
        collection_id: CollectionId,
    },
    /// Set or clear the library's own retention period, in days (ADR 041 Decision 10); a
    /// host keeps it in the library's collection snapshot.
    SetRetention(Option<u32>),
    /// Expire a deleted file whose `purge_after` passed (ADR 041 Decision 11): remove it and
    /// its memberships from the catalog and its entity from the snapshot, and record, in the
    /// same transaction, its object work under `mode` and the commit's operation ID for the
    /// host's [`super::ObjectPurger`].
    ExpireFile {
        /// The expired file.
        file_id: FileId,
        /// What its object becomes.
        mode: super::policy::ExpiryMode,
    },
    /// Store a virtual collection, replacing one with the same identifier.
    PutVirtualCollection(VirtualCollection),
    /// Remove a virtual collection and its memberships; the files stay.
    RemoveVirtualCollection(VirtualCollectionId),
    /// Add one virtual-collection membership.
    AddVirtualMember(VirtualMembership),
    /// Remove one virtual-collection membership.
    RemoveVirtualMember {
        /// The virtual collection.
        virtual_collection_id: VirtualCollectionId,
        /// The member file.
        file_id: FileId,
    },
    /// Replace a file's hide and delete state.
    SetFileState {
        /// The file.
        file_id: FileId,
        /// Its new state.
        state: FileState,
    },
    /// Remove a recoverably deleted file and its memberships for good.
    PurgeFile(FileId),
    /// Mark a non-library aggregate (collection or folder) as recoverably deleted (ADR 042
    /// Decision 8). Writes one version of that aggregate only; descendants inherit effective
    /// deleted state.
    DeleteAggregate {
        /// The aggregate UUID.
        aggregate_id: String,
        /// The deletion record (`deleted_at` and `purge_after`).
        deletion: Deletion,
    },
    /// Permanently delete a deleted non-library aggregate that has no live children
    /// (API-S-039 **Aggregates do not expire**).
    PurgeAggregate(String),
    /// Update the listing order key of one file or aggregate (API-S-039, MD-S-015).
    ReorderItem {
        /// File or aggregate UUID.
        item_id: String,
        /// New order key, or `None` to clear.
        order_key: Option<String>,
    },
}

/// Everything one command commits, applied by the host in one transaction.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogCommit {
    /// Idempotency key; a host answers a repeated key with its first receipt, before any
    /// other check.
    pub operation_id: OperationId,
    /// The library changed.
    pub library_id: LibraryId,
    /// The revision the caller read. For a commit whose first change is
    /// [`CatalogChange::CreateLibrary`] it is [`crate::library::NEW_LIBRARY_REVISION`] and is
    /// not compared: the library MUST be absent, or the commit is
    /// [`CatalogError::Conflict`]. For every other commit the library MUST exist at exactly
    /// this revision, or the commit is [`CatalogError::Conflict`].
    pub expected_revision: ExpectedRevision,
    /// The changes, in order; empty when the command changed nothing, in which case the
    /// commit is still checked against the revision rule but stores nothing.
    pub changes: Vec<CatalogChange>,
    /// The journal entry stored in the same transaction (opaque IDs only).
    pub journal: JournalEntry,
    /// Identifier the command created, kept in the receipt for replays.
    pub created_id: Option<String>,
    /// Deletion and purge-after times of the files this command newly deleted, kept in the
    /// receipt so a replay answers the first times. A file in the batch that was already
    /// deleted keeps its earlier times, which the deleted view reports per file; `None` when
    /// the command newly deleted no file.
    pub deletion: Option<Deletion>,
    /// The collections a restore created (ADR 041 Decision 9), kept in the receipt so a
    /// replay names them again; empty for every other command.
    pub restored_into: Vec<super::command::RestoredInto>,
}

/// What a committed operation answered; a replay of its operation ID answers it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitReceipt {
    /// The library changed.
    pub library_id: LibraryId,
    /// The library's revision after the commit (unchanged for a commit with no change, whose
    /// receipt is answered but never stored).
    pub revision: String,
    /// Identifier the command created, if any.
    pub created_id: Option<String>,
    /// Deletion and purge-after times of the files the command newly deleted, if any (see
    /// [`CatalogCommit::deletion`]).
    pub deletion: Option<Deletion>,
    /// The collections a restore created (see [`CatalogCommit::restored_into`]).
    pub restored_into: Vec<super::command::RestoredInto>,
}

/// A failure of the injected catalog. Details go to stdout only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogError {
    /// The expected revision did not match at commit time.
    Conflict,
    /// The store is unreachable now; a retry may succeed.
    Unavailable(String),
    /// The store failed; a retry will not help.
    Failed(String),
}

/// The library catalog a host injects. Reads see only committed state.
pub trait LibraryCatalog: Send + Sync {
    /// The receipt of an operation already committed, if any.
    fn receipt(&self, operation_id: &OperationId) -> Result<Option<CommitReceipt>, CatalogError>;

    /// One library and its revision.
    fn library(&self, library_id: &LibraryId) -> Result<Option<LibraryState>, CatalogError>;

    /// Libraries of `repository_id` after `after`, at most `limit`, in creation order.
    fn libraries(
        &self,
        repository_id: &RepositoryId,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<LibraryRecord>>, CatalogError>;

    /// One collection.
    fn collection(&self, collection_id: &CollectionId) -> Result<Option<Collection>, CatalogError>;

    /// Collections of `library_id` after `after`, at most `limit`, by (order key, ID).
    fn collections(
        &self,
        library_id: &LibraryId,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<Collection>>, CatalogError>;

    /// One virtual collection.
    fn virtual_collection(
        &self,
        virtual_collection_id: &VirtualCollectionId,
    ) -> Result<Option<VirtualCollection>, CatalogError>;

    /// Virtual collections of `library_id` after `after`, at most `limit`, by (order key, ID).
    fn virtual_collections(
        &self,
        library_id: &LibraryId,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<VirtualCollection>>, CatalogError>;

    /// Whether `file_id` is a member of `virtual_collection_id`.
    fn is_virtual_member(
        &self,
        virtual_collection_id: &VirtualCollectionId,
        file_id: &FileId,
    ) -> Result<bool, CatalogError>;

    /// The highest membership order key of `virtual_collection_id`, or `None` when it has no
    /// member. New members are ordered after it.
    fn last_member_order(
        &self,
        virtual_collection_id: &VirtualCollectionId,
    ) -> Result<Option<i64>, CatalogError>;

    /// One folder of a library's collection hierarchy.
    fn folder(&self, folder_id: &FolderId) -> Result<Option<Folder>, CatalogError>;

    /// One file with its state.
    fn file(&self, file_id: &FileId) -> Result<Option<FileEntry>, CatalogError>;

    /// Files of `listing` after `after`, at most `limit`, by (order, ID).
    fn files(
        &self,
        listing: &FileListing,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<FileEntry>>, CatalogError>;

    /// Apply `commit` atomically with its journal entry and answer the receipt. A host MUST
    /// work in this order, all in one transaction:
    ///
    /// 1. If a receipt is stored for `commit.operation_id`, answer it and change nothing.
    ///    This comes first because a retry carries the revision read before the first
    ///    attempt, which the first attempt has since advanced.
    /// 2. Check the create or revision rule of [`CatalogCommit::expected_revision`]; a
    ///    mismatch is [`CatalogError::Conflict`] with no change.
    /// 3. A commit with no change stops here: it keeps the revision, writes no version,
    ///    stores neither its journal entry nor a receipt, and answers the current revision.
    ///    A host MAY remove the operation's pending intent, since no work remains.
    /// 4. Apply every change, commit one OCFL version and advance the revision.
    /// 5. Store the journal entry and the receipt, then answer the receipt.
    ///
    /// A failure at any step MUST leave the catalog as it was.
    fn commit(&self, commit: CatalogCommit) -> Result<CommitReceipt, CatalogError>;

    /// Whether this catalog uses per-object expected revisions (API-S-039 **Expected
    /// revision**: `"0"` for newly created objects, object head version `"vN"` for edits,
    /// library aggregate head for library-level commands). Defaults to `false` for legacy
    /// catalogs not yet moved to the aggregate layout.
    fn aggregate_mode(&self) -> bool {
        false
    }

    /// Current head version of `object_id` inside `library_id` (for per-object expected
    /// revision checks), or `None` when absent or unsupported by a legacy catalog.
    fn object_revision(
        &self,
        _library_id: &LibraryId,
        _object_id: &str,
    ) -> Result<Option<String>, CatalogError> {
        Ok(None)
    }

    /// Read-only deletion preview of `aggregate_id` in `library_id` (API-S-039 **Deleting
    /// an aggregate**): counts files and aggregates beneath it and lists every virtual
    /// collection listing an affected file, capped at 1,000 with total count.
    fn deletion_preview(
        &self,
        library_id: &LibraryId,
        aggregate_id: &str,
    ) -> Result<Option<crate::canonical::hierarchy::DeletionPreview>, CatalogError> {
        default_deletion_preview(self, library_id, aggregate_id)
    }

    /// Whether `aggregate_id` in `library_id` is an aggregate in the deleted state:
    /// `Some(true)` when deleted, `Some(false)` when live, `None` when not found.
    fn is_aggregate_deleted(
        &self,
        _library_id: &LibraryId,
        _aggregate_id: &str,
    ) -> Result<Option<bool>, CatalogError> {
        Ok(None)
    }

    /// Whether any live (unexpired, non-permanently-deleted) file or aggregate in
    /// `library_id` names `aggregate_id` as its parent.
    fn has_live_children(
        &self,
        _library_id: &LibraryId,
        _aggregate_id: &str,
    ) -> Result<bool, CatalogError> {
        Ok(false)
    }
}

/// Default deletion preview computed from the legacy `LibraryCatalog` query methods (used by
/// non-aggregate catalogs; aggregate catalogs override [`LibraryCatalog::deletion_preview`]
/// with full folder-hierarchy counts). Paginates files and virtual collections in bounded
/// pages and intersects each virtual collection's members instead of issuing N x M queries.
fn default_deletion_preview<C: LibraryCatalog + ?Sized>(
    catalog: &C,
    library_id: &LibraryId,
    aggregate_id: &str,
) -> Result<Option<crate::canonical::hierarchy::DeletionPreview>, CatalogError> {
    let Ok(col_id) = CollectionId::new(aggregate_id) else {
        return Ok(None);
    };
    let Some(col) = catalog.collection(&col_id)? else {
        return Ok(None);
    };
    if col.library_id() != library_id {
        return Ok(None);
    }
    let file_ids = collect_collection_files(catalog, library_id, &col_id)?;
    let mut others = matching_virtual_collections(catalog, library_id, &file_ids)?;
    let other_aggregates_total = others.len();
    others.truncate(crate::canonical::hierarchy::MAX_DELETION_PREVIEW_AGGREGATES);
    Ok(Some(crate::canonical::hierarchy::DeletionPreview {
        aggregate_id: aggregate_id.to_string(),
        file_count: file_ids.len(),
        aggregate_count: 0,
        other_aggregates: others,
        other_aggregates_total,
    }))
}

/// Collect every file ID in `col_id` across all visibilities in bounded pages.
fn collect_collection_files<C: LibraryCatalog + ?Sized>(
    catalog: &C,
    library_id: &LibraryId,
    col_id: &CollectionId,
) -> Result<std::collections::BTreeSet<String>, CatalogError> {
    let mut file_ids = std::collections::BTreeSet::new();
    for visibility in [
        VisibilityFilter::Ordinary,
        VisibilityFilter::Hidden,
        VisibilityFilter::Deleted,
    ] {
        let listing = FileListing {
            library_id: library_id.clone(),
            scope: FileScope::Collection {
                collection_id: col_id.clone(),
            },
            visibility,
        };
        let mut cursor: Option<PageKey> = None;
        for _ in 0..1_000 {
            let page = catalog.files(&listing, cursor.as_ref(), 1_000)?;
            cursor = page.last().map(|k| k.key.clone());
            let done = page.len() < 1_000;
            for keyed in page {
                file_ids.insert(keyed.item.file.id().as_str().to_string());
            }
            if done {
                break;
            }
        }
    }
    Ok(file_ids)
}

/// List every virtual collection in `library_id` that contains at least one file in
/// `file_ids`, reading each virtual collection's members in bounded pages.
fn matching_virtual_collections<C: LibraryCatalog + ?Sized>(
    catalog: &C,
    library_id: &LibraryId,
    file_ids: &std::collections::BTreeSet<String>,
) -> Result<Vec<crate::canonical::hierarchy::OtherAggregateRef>, CatalogError> {
    let mut others = Vec::new();
    if file_ids.is_empty() {
        return Ok(others);
    }
    let mut vc_cursor: Option<PageKey> = None;
    for _ in 0..1_000 {
        let vcs = catalog.virtual_collections(library_id, vc_cursor.as_ref(), 1_000)?;
        vc_cursor = vcs.last().map(|k| k.key.clone());
        let done = vcs.len() < 1_000;
        for keyed in vcs {
            let vc = keyed.item;
            if virtual_collection_hits(catalog, library_id, vc.id(), file_ids)? {
                others.push(crate::canonical::hierarchy::OtherAggregateRef {
                    aggregate_id: vc.id().as_str().to_string(),
                    title: vc.title().to_string(),
                    kind: filesquid_metadata::aggregate::TYPE_VIRTUAL_COLLECTION.to_string(),
                });
            }
        }
        if done {
            break;
        }
    }
    Ok(others)
}

/// Whether `vc_id` lists at least one file in `file_ids`.
fn virtual_collection_hits<C: LibraryCatalog + ?Sized>(
    catalog: &C,
    library_id: &LibraryId,
    vc_id: &VirtualCollectionId,
    file_ids: &std::collections::BTreeSet<String>,
) -> Result<bool, CatalogError> {
    for visibility in [
        VisibilityFilter::Ordinary,
        VisibilityFilter::Hidden,
        VisibilityFilter::Deleted,
    ] {
        let listing = FileListing {
            library_id: library_id.clone(),
            scope: FileScope::VirtualCollection {
                virtual_collection_id: vc_id.clone(),
            },
            visibility,
        };
        let mut cursor: Option<PageKey> = None;
        for _ in 0..1_000 {
            let page = catalog.files(&listing, cursor.as_ref(), 1_000)?;
            cursor = page.last().map(|k| k.key.clone());
            let done = page.len() < 1_000;
            if page
                .iter()
                .any(|k| file_ids.contains(k.item.file.id().as_str()))
            {
                return Ok(true);
            }
            if done {
                break;
            }
        }
    }
    Ok(false)
}
