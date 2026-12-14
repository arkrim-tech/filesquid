//! The FileSquid OCFL application profile: how a library's organisation and files become
//! canonical OCFL objects, and how they are read back (Task DE-0.3; API-S-008, API-S-026;
//! [ADR 005](../../../../../../resources/architecture/005-sqlite-local-postgres-hosted.md),
//! [ADR 010](../../../../../../resources/architecture/010-ocfl-1-1-dual-profile.md),
//! [ADR 023](../../../../../../resources/architecture/023-filesquid-ocfl-engine-and-parquet.md)).
//!
//! The meaning lives here once, for every host: the layout ([`layout`]), the entity encoding
//! ([`entity`]), the operation message that carries a receipt ([`message`]), a file's original
//! and its metadata record holding its original name ([`original`]), the name a sharing
//! or publication output gives a file ([`outgoing`]), the profile
//! transform seam ([`ProfileTransform`]), and commits and reads through the `filesquid-ocfl`
//! change model, generic over the host's storage backend ([`store`]). A host coordinates the
//! sequence of ADR 005 around it: record intent, commit the snapshot version, then update its
//! catalog from the published receipt, and reconcile from the snapshot after a crash.
//!
//! **The aggregate layout** (Task API-F2.36; API-S-039,
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md))
//! replaces the snapshot-only layout above. The library itself and each collection, folder
//! and virtual collection is an aggregate object ([`aggregate`]); every file and aggregate
//! carries `parent_id` in its own record (one aggregate, or empty for the library aggregate,
//! a collection and a virtual collection, which sit at the top), and the hierarchy rules, the home collection, the
//! collection logical path and the effective deleted state follow from those links
//! ([`hierarchy`]); a refusal carries a fixed code and is journaled once ([`refusal`]); a
//! change is one version of the changed object, and the snapshot is derived from the objects,
//! brought up to date last and rebuilt from them alone ([`derived`], [`objects`],
//! [`profile`]). The commands and routes still write the snapshot-only layout through
//! [`commit_snapshot_with`] and [`read_snapshot`] until Task API-F2.37 moves them onto
//! [`profile::Profile`]; the two layouts are never written to one storage root.

pub mod aggregate;
pub mod collection_path;
pub mod copy;
pub mod derived;
pub mod entity;
mod error;
pub mod hierarchy;
pub mod layout;
pub mod message;
pub mod objects;
pub mod original;
pub mod outgoing;
pub mod profile;
pub mod refusal;
mod snapshot_store;
pub mod store;
pub mod tombstone;
mod transform;
mod unregistered;
pub mod upload;

pub use collection_path::ItemKind;
pub use copy::{copy_record, source_reference, CopyInput, SOURCE_TERM};
pub use entity::{LibraryHead, SnapshotEntity, SnapshotFile, VirtualEntry, ENTITY_SCHEMA};
pub use error::CanonicalError;
pub use layout::{
    file_object_id, file_object_root, snapshot_object_id, touched, SnapshotKey, SNAPSHOT_ROOT,
};
pub use message::{operation_kind, operation_message, parse_operation_message, OperationRecord};
pub use original::{FileOriginal, COMPANION_SUFFIX};
pub use outgoing::{outgoing_name, OutgoingNames};
pub use store::{
    commit_file_original, commit_snapshot, commit_snapshot_with, commit_staged_original,
    create_storage_root, read_commit_journal, read_file_original, read_object_journal,
    read_snapshot, read_version_journal, snapshot_library_id, BoundMeta, LibrarySnapshot,
    SnapshotDelta, HISTORY_PREFIX, JOURNAL_SUFFIX, MAX_JOURNAL_LINES,
};
pub use transform::{OwnerReadable, ProfileTransform};
pub use unregistered::{unregistered_file_objects, FILES_ROOT};
pub use upload::{ascii_name_form, new_upload_record, reupload_record, UploadInput};
