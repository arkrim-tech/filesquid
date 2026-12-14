//! The async, runtime-agnostic storage backend trait (OCFL-S-007, ADR 025
//! Decision 2). The engine reaches bytes only through this trait.

use std::collections::BTreeSet;
use std::future::Future;

use super::error::StorageError;
use super::key::{validate_prefix, StorageKey};
use super::types::{
    check_dir_request, ByteRange, CompletedPart, DirEntries, ListPage, ObjectMeta, Precondition,
    UploadId, MAX_DIR_ENTRIES, MAX_LIST_PAGE,
};

/// `Send` on native targets and nothing on `wasm32`, so backend futures can
/// cross threads in native hosts without forcing `Send` on browser futures.
#[cfg(not(target_arch = "wasm32"))]
pub trait MaybeSend: Send {}
#[cfg(not(target_arch = "wasm32"))]
impl<T: Send + ?Sized> MaybeSend for T {}

/// `Send` on native targets and nothing on `wasm32`.
#[cfg(target_arch = "wasm32")]
pub trait MaybeSend {}
#[cfg(target_arch = "wasm32")]
impl<T: ?Sized> MaybeSend for T {}

/// `Sync` on native targets and nothing on `wasm32`.
#[cfg(not(target_arch = "wasm32"))]
pub trait MaybeSync: Sync {}
#[cfg(not(target_arch = "wasm32"))]
impl<T: Sync + ?Sized> MaybeSync for T {}

/// `Sync` on native targets and nothing on `wasm32`.
#[cfg(target_arch = "wasm32")]
pub trait MaybeSync {}
#[cfg(target_arch = "wasm32")]
impl<T: ?Sized> MaybeSync for T {}

/// One storage interface for every backend: local filesystem, S3-compatible
/// object storage and in-memory.
///
/// The trait is async and does not depend on an executor: the host drives the
/// futures with whatever runtime it has (Tokio in `filesquid-server`, the
/// browser event loop on `wasm32`). Futures are `Send` on native targets and
/// carry no `Send` bound on `wasm32` ([`MaybeSend`]).
///
/// Every byte transfer is bounded: [`get_range`](Self::get_range) reads at
/// most [`MAX_CHUNK_BYTES`](super::MAX_CHUNK_BYTES), [`put`](Self::put)
/// writes at most [`MAX_PUT_BYTES`](super::MAX_PUT_BYTES), and larger objects
/// go through multipart upload. Use [`ChunkReader`](super::ChunkReader) and
/// [`MultipartWriter`](super::MultipartWriter) to stream.
///
/// Canonical heads (OCFL root inventories, `vN` reservations) MUST be written
/// with [`put_if`](Self::put_if) so a competing writer can never silently
/// overwrite them (ADR 012).
pub trait StorageBackend: MaybeSend + MaybeSync {
    /// Whether this backend's entity tags are the lowercase hex SHA-256 of
    /// the stored bytes. Readers such as
    /// [`read_verified`](super::read_verified) then also check the bytes they
    /// read against the tag. Defaults to `false`: tags are opaque and only
    /// compared for equality.
    fn content_addressed_tags(&self) -> bool {
        false
    }

    /// Check that the storage hierarchy under the directory `prefix` (empty
    /// for the whole root, or a key that MAY end with one `/`) holds only
    /// plain objects: no soft link, no hard link, no empty directory and no
    /// other entry that is not a regular file (ADR 016 layout constraints).
    ///
    /// Object stores have no links and no directories, so the default only
    /// validates `prefix`. Backends over a file system override it.
    ///
    /// # Errors
    ///
    /// [`StorageError::InvalidKey`] for a prefix that could escape the root,
    /// [`StorageError::SymlinkForbidden`],
    /// [`StorageError::HardLinkForbidden`] or
    /// [`StorageError::EmptyDirectoryForbidden`] naming the first offending
    /// key, or a backend error.
    fn check_hierarchy(
        &self,
        prefix: &str,
    ) -> impl Future<Output = Result<(), StorageError>> + MaybeSend {
        let checked = validate_prefix(prefix);
        async move { checked }
    }

    /// Check the immediate entries of one directory level `prefix` (empty for
    /// the storage root, or a key with or without a trailing `/`) without
    /// descending into sub-directories: no soft link, no hard link, no
    /// non-regular entry, and (when `prefix` is non-empty) no empty
    /// directory, bounded by `max_entries` (at most
    /// [`MAX_DIR_ENTRIES`](super::MAX_DIR_ENTRIES)).
    ///
    /// Object stores have no links and no directories, so the default only
    /// validates `prefix` and `max_entries`. Filesystem backends override it.
    ///
    /// # Errors
    ///
    /// [`StorageError::InvalidKey`], [`StorageError::InvalidArgument`],
    /// [`StorageError::LimitExceeded`], [`StorageError::SymlinkForbidden`],
    /// [`StorageError::HardLinkForbidden`],
    /// [`StorageError::EmptyDirectoryForbidden`], or a backend error.
    fn check_hierarchy_level(
        &self,
        prefix: &str,
        max_entries: usize,
    ) -> impl Future<Output = Result<(), StorageError>> + MaybeSend {
        let checked = check_dir_request(prefix, max_entries).map(|_| ());
        async move { checked }
    }

    /// List the immediate files and sub-directories of one directory level
    /// `prefix` (empty for the storage root, or a key with or without a
    /// trailing `/`), in lexical byte order, without descending into
    /// sub-directories, bounded by `max_entries` (at most
    /// [`MAX_DIR_ENTRIES`](super::MAX_DIR_ENTRIES)).
    ///
    /// The default implementation pages through [`list`](Self::list) and
    /// collects immediate child names. Shipped backends override it so
    /// sub-directories are never read.
    ///
    /// # Errors
    ///
    /// [`StorageError::InvalidKey`], [`StorageError::InvalidArgument`],
    /// [`StorageError::LimitExceeded`], or a backend error.
    fn list_dir(
        &self,
        prefix: &str,
        max_entries: usize,
    ) -> impl Future<Output = Result<DirEntries, StorageError>> + MaybeSend {
        default_list_dir(self, prefix, max_entries)
    }

    /// Store `bytes` at `key`, replacing any object there. Readers see either
    /// the old or the new bytes, never a mix.
    ///
    /// # Errors
    ///
    /// [`StorageError::LimitExceeded`] above `MAX_PUT_BYTES`, or a backend error.
    fn put(
        &self,
        key: &StorageKey,
        bytes: &[u8],
    ) -> impl Future<Output = Result<ObjectMeta, StorageError>> + MaybeSend;

    /// Store `bytes` at `key` only if `precondition` holds (compare-and-swap).
    ///
    /// # Errors
    ///
    /// [`StorageError::PreconditionFailed`] when it does not hold; nothing is
    /// written. Otherwise as [`put`](Self::put).
    fn put_if(
        &self,
        key: &StorageKey,
        bytes: &[u8],
        precondition: &Precondition,
    ) -> impl Future<Output = Result<ObjectMeta, StorageError>> + MaybeSend;

    /// Read the bytes of `range`. Returns fewer bytes than requested at the end
    /// of the object and none when `range` starts at or after the end.
    ///
    /// # Errors
    ///
    /// [`StorageError::NotFound`] when no object is stored at `key`.
    fn get_range(
        &self,
        key: &StorageKey,
        range: ByteRange,
    ) -> impl Future<Output = Result<Vec<u8>, StorageError>> + MaybeSend;

    /// Return the size and entity tag of the object at `key`.
    ///
    /// # Errors
    ///
    /// [`StorageError::NotFound`] when no object is stored at `key`.
    fn head(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<ObjectMeta, StorageError>> + MaybeSend;

    /// Return whether an object is stored at `key`.
    ///
    /// # Errors
    ///
    /// A backend error; a missing object is `Ok(false)`.
    fn exists(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<bool, StorageError>> + MaybeSend;

    /// List one page of keys that start with `prefix`, in lexical byte order,
    /// strictly after `start_after`, at most `limit` (1 to
    /// [`MAX_LIST_PAGE`](super::MAX_LIST_PAGE)) keys.
    ///
    /// # Errors
    ///
    /// [`StorageError::InvalidKey`] for a prefix that could escape the root,
    /// [`StorageError::LimitExceeded`] for a page above the bound.
    fn list(
        &self,
        prefix: &str,
        start_after: Option<&StorageKey>,
        limit: usize,
    ) -> impl Future<Output = Result<ListPage, StorageError>> + MaybeSend;

    /// Delete the object at `key`. Deleting a missing object succeeds. Intended
    /// for staging and recovery, never for published OCFL versions.
    ///
    /// # Errors
    ///
    /// A backend error.
    fn delete(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<(), StorageError>> + MaybeSend;

    /// Open a multipart upload that will publish at `key` on completion.
    ///
    /// # Errors
    ///
    /// A backend error.
    fn create_multipart(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<UploadId, StorageError>> + MaybeSend;

    /// Upload part `part_number` (1 to [`MAX_PARTS`](super::MAX_PARTS)) of at
    /// most [`MAX_PART_BYTES`](super::MAX_PART_BYTES).
    ///
    /// # Errors
    ///
    /// [`StorageError::UnknownUpload`], [`StorageError::InvalidArgument`] or
    /// [`StorageError::LimitExceeded`].
    fn upload_part(
        &self,
        upload: &UploadId,
        part_number: u32,
        bytes: &[u8],
    ) -> impl Future<Output = Result<CompletedPart, StorageError>> + MaybeSend;

    /// Publish the parts, in ascending part order, as one object, optionally
    /// only if `precondition` holds. On success the upload is closed; on
    /// failure it stays open for a retry or [`abort_multipart`](Self::abort_multipart).
    ///
    /// # Errors
    ///
    /// [`StorageError::PartMismatch`], [`StorageError::PreconditionFailed`],
    /// [`StorageError::InvalidArgument`] or [`StorageError::UnknownUpload`].
    fn complete_multipart(
        &self,
        upload: &UploadId,
        parts: &[CompletedPart],
        precondition: Option<&Precondition>,
    ) -> impl Future<Output = Result<ObjectMeta, StorageError>> + MaybeSend;

    /// Discard an open upload and every part stored for it.
    ///
    /// # Errors
    ///
    /// [`StorageError::UnknownUpload`] when it is not open.
    fn abort_multipart(
        &self,
        upload: &UploadId,
    ) -> impl Future<Output = Result<(), StorageError>> + MaybeSend;
}

/// Hard cap on raw keys scanned by [`default_list_dir`] when a backend does
/// not override [`StorageBackend::list_dir`]: sized above [`MAX_DIR_ENTRIES`]
/// so the default never rejects a directory solely for exceeding
/// `MAX_WALK_ENTRIES`, while still bounding recursive fallback scans.
const MAX_DEFAULT_LIST_DIR_KEYS: usize = MAX_DIR_ENTRIES.saturating_mul(2);

/// Default implementation of [`StorageBackend::list_dir`] over
/// [`StorageBackend::list`], bounded by `max_entries` and
/// [`MAX_DEFAULT_LIST_DIR_KEYS`].
async fn default_list_dir<B: StorageBackend + ?Sized>(
    backend: &B,
    prefix: &str,
    max_entries: usize,
) -> Result<DirEntries, StorageError> {
    let dir_prefix = check_dir_request(prefix, max_entries)?;
    let mut files = BTreeSet::new();
    let mut dirs = BTreeSet::new();
    let mut after: Option<StorageKey> = None;
    let mut keys_seen = 0usize;
    for _ in 0..=MAX_DEFAULT_LIST_DIR_KEYS {
        let page = backend
            .list(&dir_prefix, after.as_ref(), MAX_LIST_PAGE)
            .await?;
        keys_seen = keys_seen.saturating_add(page.keys.len());
        if keys_seen > MAX_DEFAULT_LIST_DIR_KEYS {
            return Err(StorageError::LimitExceeded {
                what: "listing directory entries",
                limit: MAX_DEFAULT_LIST_DIR_KEYS as u64,
            });
        }
        collect_level_entries(&dir_prefix, &page.keys, max_entries, &mut files, &mut dirs)?;
        match next_dir_cursor(&page, after.as_ref())? {
            None => {
                return Ok(DirEntries {
                    files: files.into_iter().collect(),
                    dirs: dirs.into_iter().collect(),
                })
            }
            Some(next) => after = Some(next),
        }
    }
    Err(StorageError::LimitExceeded {
        what: "listing directory entries",
        limit: MAX_DEFAULT_LIST_DIR_KEYS as u64,
    })
}

/// Record the immediate child names from `keys` under `dir_prefix`, failing
/// as soon as `files.len() + dirs.len()` exceeds `max_entries`.
fn collect_level_entries(
    dir_prefix: &str,
    keys: &[StorageKey],
    max_entries: usize,
    files: &mut BTreeSet<String>,
    dirs: &mut BTreeSet<String>,
) -> Result<(), StorageError> {
    for key in keys {
        let Some(rest) = key.as_str().strip_prefix(dir_prefix) else {
            continue;
        };
        match rest.split_once('/') {
            Some((dir, _)) => dirs.insert(dir.to_string()),
            None => files.insert(rest.to_string()),
        };
        if files.len().saturating_add(dirs.len()) > max_entries {
            return Err(StorageError::LimitExceeded {
                what: "entries in one directory level",
                limit: max_entries as u64,
            });
        }
    }
    Ok(())
}

/// Validate the continuation of a `list` page inside `default_list_dir`.
fn next_dir_cursor(
    page: &ListPage,
    previous: Option<&StorageKey>,
) -> Result<Option<StorageKey>, StorageError> {
    let Some(next) = page.next.clone() else {
        return Ok(None);
    };
    let Some(last) = page.keys.last() else {
        return Err(StorageError::Backend {
            reason: format!("an empty listing page carries the continuation {next}"),
        });
    };
    if *last != next || previous.is_some_and(|before| next <= *before) {
        return Err(StorageError::Backend {
            reason: format!("listing continuation {next} is invalid or made no progress"),
        });
    }
    Ok(Some(next))
}
