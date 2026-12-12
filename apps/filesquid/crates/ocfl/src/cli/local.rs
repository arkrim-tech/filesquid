//! The directories an OCFL command works on: an object directory or a
//! storage root on the local filesystem, and the work directory outside
//! them that holds version reservations and staged changes.
//!
//! Every function that opens a directory creates the backend's staging
//! directories in the system temporary directory (file I/O through
//! [`FsBackend`]); nothing is written inside an object or storage root
//! until a commit.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use super::args::Parsed;
use super::text::error_text;
use crate::change::{ChangeModel, StagingArea};
use crate::digest::DigestAlgorithm;
use crate::logical_file::reject_git_in_ocfl_root;
use crate::read::Object;
use crate::storage::{complete_immediately, FsBackend, StorageBackend, StorageKey};
use crate::write::{LeaseConfig, LeaseStore, SystemClock};

/// The work directory's name in the system temporary directory. It is the
/// directory the metadata commands of `fsquid` already use, so every
/// `fsquid` writer of one object directory reserves versions in one place.
pub const WORK_DIR: &str = "filesquid-metadata";

/// The lease store of the OCFL commands.
pub(super) type Leases = LeaseStore<FsBackend, SystemClock>;

/// The change model of the OCFL commands.
pub(super) type Model<'a> = ChangeModel<'a, FsBackend, Leases, FsBackend>;

/// The prefix, inside the work directory, of the version reservations of
/// the object directory `resolved_dir` (its path with links, `.` and `..`
/// resolved): `leases/<sha256 of the path>`. Every writer of one directory
/// shares it, and other directories never wait on it. Pure.
pub fn lease_prefix(resolved_dir: &Path) -> String {
    format!("leases/{}", dir_key(resolved_dir))
}

/// The sha256 of the resolved directory path. Pure.
fn dir_key(resolved_dir: &Path) -> String {
    DigestAlgorithm::Sha256.digest_hex(resolved_dir.to_string_lossy().as_bytes())
}

/// The directory `--object` names (default `.`). Pure.
pub(super) fn object_arg<'a>(parsed: &Parsed<'a>) -> &'a str {
    parsed.value("--object").unwrap_or(".")
}

/// Open `dir` as a storage backend (creates staging directories in the
/// system temporary directory).
///
/// # Errors
///
/// A message when the directory cannot be resolved or has no staging
/// directory outside it.
pub(super) fn open_backend(dir: &str) -> Result<FsBackend, String> {
    FsBackend::with_default_staging(dir).map_err(|err| error_text(&err))
}

/// Read the object whose root is the root of `storage` (file I/O).
///
/// # Errors
///
/// A message when the directory holds no readable OCFL 1.1 object.
pub(super) fn read_object(storage: &FsBackend) -> Result<Object<'_, FsBackend>, String> {
    block(Object::open(storage, ""))?.map_err(|err| error_text(&err))
}

/// The output of `future`, which a local backend completes on its first
/// poll.
///
/// # Errors
///
/// A message when the future is not ready at once.
pub(super) fn block<F: std::future::Future>(future: F) -> Result<F::Output, String> {
    complete_immediately(future).map_err(|err| error_text(&err))
}

/// An object directory opened for the change model.
pub(super) struct ObjectDir {
    /// The object directory; the object is its root.
    storage: FsBackend,
    /// Version reservations in the work directory.
    leases: Leases,
    /// The work directory.
    work: FsBackend,
    /// This directory's staging prefix in the work directory.
    staging_prefix: String,
    /// This run's writer name, shown to a writer that finds the object
    /// reserved. Fencing rests on the lease token, not on this name.
    holder: String,
    /// The object identifier.
    object_id: String,
}

impl ObjectDir {
    /// Open the object directory `--object` names, with the identifier
    /// `--id` names: required for a directory without an object, and
    /// checked against an existing object's identifier (file I/O; creates
    /// the work directory, never the object directory).
    ///
    /// # Errors
    ///
    /// A message for a Git working tree, a missing or different
    /// identifier, a work directory inside the object directory, or a
    /// backend failure.
    pub(super) fn open(parsed: &Parsed<'_>) -> Result<Self, String> {
        let dir = object_arg(parsed);
        reject_git_in_ocfl_root(Path::new(dir)).map_err(|err| error_text(&err))?;
        let storage = open_backend(dir)?;
        let object_id = resolve_id(&storage, parsed.value("--id"), dir)?;
        let work_dir = std::env::temp_dir().join(WORK_DIR);
        let work = FsBackend::with_default_staging(&work_dir).map_err(|err| error_text(&err))?;
        if work.root().starts_with(storage.root()) {
            return Err(format!(
                "the work directory {} is inside the object directory",
                work.root().display()
            ));
        }
        let key = dir_key(storage.root());
        let lease_backend =
            FsBackend::with_default_staging(&work_dir).map_err(|err| error_text(&err))?;
        let prefix = lease_prefix(storage.root());
        let leases = LeaseStore::new(lease_backend, &prefix, SystemClock, LeaseConfig::default())
            .map_err(|err| error_text(&err))?;
        Ok(Self {
            storage,
            leases,
            work,
            staging_prefix: format!("ocfl-changes/{key}"),
            holder: holder_name(),
            object_id,
        })
    }

    /// The object directory as a backend.
    pub(super) fn storage(&self) -> &FsBackend {
        &self.storage
    }

    /// The change model of the object, staging in the work directory under
    /// a prefix that later runs find again.
    ///
    /// # Errors
    ///
    /// A message for a staging prefix that is not a valid storage key.
    pub(super) fn model(&self) -> Result<Model<'_>, String> {
        let staging =
            StagingArea::new(&self.work, &self.staging_prefix).map_err(|err| error_text(&err))?;
        Ok(ChangeModel::new(
            &self.storage,
            &self.leases,
            self.holder.clone(),
            "",
            self.object_id.clone(),
            staging,
        ))
    }
}

/// The identifier of the object in `storage`, checked against `named`;
/// `named` itself when the directory holds no object yet (file I/O).
///
/// # Errors
///
/// A message when the directory holds no object and no identifier was
/// named, or holds another object than the one named.
fn resolve_id(storage: &FsBackend, named: Option<&str>, dir: &str) -> Result<String, String> {
    let inventory = StorageKey::new("inventory.json").map_err(|err| error_text(&err))?;
    let exists = block(storage.exists(&inventory))?.map_err(|err| error_text(&err))?;
    if !exists {
        return named.map(str::to_string).ok_or_else(|| {
            format!("{dir} holds no OCFL object yet; pass --id <object-id> to create it")
        });
    }
    let object = read_object(storage)?;
    match named {
        Some(id) if id != object.id() => Err(format!(
            "{dir} holds the object {:?}, not {id:?}",
            object.id()
        )),
        _ => Ok(object.id().to_string()),
    }
}

/// A writer name for this run: `fsquid-ocfl-` and the nanoseconds since
/// 1970 (0 when the clock is set earlier). Reads the system clock.
fn holder_name() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    format!("fsquid-ocfl-{nanos}")
}
